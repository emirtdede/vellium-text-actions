//! Windows Composition host backdrop and a transparent Direct2D foreground.
use super::{Action, PanelDivider, SlotLabel, Surface, icon_paths};
use crate::ui_common::{
    ThemeSurface, colorref_to_d2d, create_outer_arc, create_wedge, draw_app_emblem,
    resolve_active_theme_surface, theme_wants_backdrop,
};
use std::cell::RefCell;
use std::sync::{
    OnceLock,
    atomic::{AtomicU8, Ordering},
};
use windows::{
    Foundation::{Size, TimeSpan},
    Graphics::{
        DirectX::{DirectXAlphaMode, DirectXPixelFormat},
        SizeInt32,
    },
    System::DispatcherQueueController,
    UI::{
        Color,
        Composition::{Desktop::DesktopWindowTarget, *},
    },
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            Direct3D::*,
            Direct3D11::*,
            DirectWrite::*,
            Dwm::*,
            Dxgi::*,
            Gdi::*,
        },
        System::{
            Com::*,
            Registry::*,
            WinRT::{Composition::*, *},
        },
    },
    core::{Interface, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2, Vector3};

thread_local! {
    static QUEUE: RefCell<Option<DispatcherQueueController>> = const { RefCell::new(None) };
}

pub(super) fn shutdown_thread() {
    let controller = QUEUE.with(|cell| cell.borrow_mut().take());
    if let Some(controller) = controller {
        let _ = controller.ShutdownQueueAsync();
        drop(controller);
        // SAFETY: Balanced with the single CoInitializeEx performed when creating QUEUE.
        unsafe { CoUninitialize() };
    }
}

struct WheelGeometryCache {
    key: (u32, u32, u32, usize),
    wedges: Vec<ID2D1PathGeometry>,
    arcs: Vec<ID2D1PathGeometry>,
}

impl WheelGeometryCache {
    fn build(
        factory: &ID2D1Factory1,
        logical_w: f32,
        logical_h: f32,
        inner_r: f32,
        count: usize,
    ) -> Option<Self> {
        if count == 0 {
            return None;
        }
        let center = Vector2 {
            X: logical_w * 0.5,
            Y: logical_h * 0.5,
        };
        let outer_r = (logical_w.min(logical_h) * 0.5).max(1.0);
        let gap = 4.5_f32;
        let wedge_outer = (outer_r - 1.5).max(inner_r + 4.0);
        let wedge_inner = inner_r + 2.0;
        let mut wedges = Vec::with_capacity(count);
        let mut arcs = Vec::with_capacity(count);
        for index in 0..count {
            wedges.push(
                create_wedge(factory, center, wedge_inner, wedge_outer, index, count, gap).ok()?,
            );
            arcs.push(
                create_outer_arc(factory, center, wedge_outer - 1.2, index, count, gap).ok()?,
            );
        }
        Some(Self {
            key: (
                logical_w.to_bits(),
                logical_h.to_bits(),
                inner_r.to_bits(),
                count,
            ),
            wedges,
            arcs,
        })
    }
}

pub(super) struct Glass {
    hwnd: HWND,
    target: DesktopWindowTarget,
    compositor: Compositor,
    root: ContainerVisual,
    backdrop_layer: ContainerVisual,
    tint_brush: CompositionColorBrush,
    geometry: CompositionRoundedRectangleGeometry,
    surface: CompositionDrawingSurface,
    _graphics: CompositionGraphicsDevice,
    foreground: SpriteVisual,
    factory: ID2D1Factory1,
    stroke_round: ID2D1StrokeStyle,
    format: IDWriteTextFormat,
    hub_format: IDWriteTextFormat,
    subwheel_format: IDWriteTextFormat,
    subhub_sub_format: IDWriteTextFormat,
    menu_format: IDWriteTextFormat,
    menu_info_format: IDWriteTextFormat,
    pager_format: IDWriteTextFormat,
    dimensions: (i32, i32, bool, i32),
    supports_host_backdrop: bool,
    host_backdrop_on: bool,
    backdrop_visible: bool,
    last_tint: Option<Color>,
    wheel_cache: Option<WheelGeometryCache>,
}

impl Drop for Glass {
    fn drop(&mut self) {
        let _ = self.target.SetRoot(None::<&Visual>);
        let _ = self.target.Close();
        let _ = self.compositor.Close();
    }
}

impl Glass {
    pub(super) fn new(hwnd: HWND) -> Result<Self> {
        // SAFETY: Dispatcher and Composition objects are created and used on the owning UI thread.
        unsafe {
            QUEUE.with(|cell| {
                let mut slot = cell.borrow_mut();
                if slot.is_none() {
                    CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
                    let queue = CreateDispatcherQueueController(DispatcherQueueOptions {
                        dwSize: size_of::<DispatcherQueueOptions>() as u32,
                        threadType: DQTYPE_THREAD_CURRENT,
                        apartmentType: DQTAT_COM_NONE,
                    });
                    if queue.is_err() {
                        CoUninitialize();
                    }
                    *slot = Some(queue?);
                }
                Ok::<(), windows::core::Error>(())
            })?;
            let device = create_d3d11_device()?;
            let factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let stroke_round: ID2D1StrokeStyle = factory
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES1 {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        dashCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        miterLimit: 10.0,
                        dashStyle: D2D1_DASH_STYLE_SOLID,
                        dashOffset: 0.0,
                        transformType: D2D1_STROKE_TRANSFORM_TYPE_NORMAL,
                    },
                    None,
                )?
                .into();
            let d2d = factory.CreateDevice(&device.cast::<IDXGIDevice>()?)?;
            struct CompVisuals {
                root: ContainerVisual,
                backdrop_layer: ContainerVisual,
                tint_brush: CompositionColorBrush,
                geometry: CompositionRoundedRectangleGeometry,
                foreground: SpriteVisual,
                supports_host_backdrop: bool,
            }
            struct CompBundle {
                target: DesktopWindowTarget,
                visuals: CompVisuals,
                surface: CompositionDrawingSurface,
                graphics: CompositionGraphicsDevice,
            }
            struct TextFormats {
                format: IDWriteTextFormat,
                hub_format: IDWriteTextFormat,
                subwheel_format: IDWriteTextFormat,
                subhub_sub_format: IDWriteTextFormat,
                menu_format: IDWriteTextFormat,
                menu_info_format: IDWriteTextFormat,
                pager_format: IDWriteTextFormat,
            }
            let compositor = Compositor::new()?;
            let init = (|| -> Result<CompBundle> {
                let graphics = compositor
                    .cast::<ICompositorInterop>()?
                    .CreateGraphicsDevice(&d2d)?;
                let surface = graphics.CreateDrawingSurface(
                    Size {
                        Width: 1.0,
                        Height: 1.0,
                    },
                    DirectXPixelFormat::B8G8R8A8UIntNormalized,
                    DirectXAlphaMode::Premultiplied,
                )?;
                let on = 1_i32;
                // DWMWA_USE_HOSTBACKDROPBRUSH is Windows 11 (22000+) only. Treat failure as
                // non-fatal so Windows 10 (19041+) still renders crisp DirectComposition surfaces.
                let dwm_backdrop_ok = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_USE_HOSTBACKDROPBRUSH,
                    (&on as *const i32).cast(),
                    4,
                )
                .is_ok();
                let target = compositor
                    .cast::<ICompositorDesktopInterop>()?
                    .CreateDesktopWindowTarget(hwnd, true)?;
                let build_visuals = (|| -> Result<CompVisuals> {
                    let root = compositor.CreateContainerVisual()?;
                    let fill = Vector2 { X: 1.0, Y: 1.0 };
                    root.SetRelativeSizeAdjustment(fill)?;

                    let backdrop_layer = compositor.CreateContainerVisual()?;
                    backdrop_layer.SetRelativeSizeAdjustment(fill)?;
                    let geometry = compositor.CreateRoundedRectangleGeometry()?;
                    root.SetClip(&compositor.CreateGeometricClipWithGeometry(&geometry)?)?;

                    let tint_brush = compositor.CreateColorBrushWithColor(Color {
                        A: 48,
                        R: 22,
                        G: 28,
                        B: 40,
                    })?;
                    let host_brush = dwm_backdrop_ok
                        .then(|| compositor.CreateHostBackdropBrush().ok())
                        .flatten();
                    let supports_host_backdrop = host_brush.is_some();
                    HOST_BACKDROP_RUNTIME.store(
                        if supports_host_backdrop { 2 } else { 1 },
                        Ordering::Relaxed,
                    );
                    if let Some(brush) = host_brush {
                        let backdrop = compositor.CreateSpriteVisual()?;
                        backdrop.SetRelativeSizeAdjustment(fill)?;
                        backdrop.SetBrush(&brush)?;
                        let tint = compositor.CreateSpriteVisual()?;
                        tint.SetRelativeSizeAdjustment(fill)?;
                        tint.SetBrush(&tint_brush)?;
                        let bg_children = backdrop_layer.Children()?;
                        bg_children.InsertAtTop(&backdrop)?;
                        bg_children.InsertAtTop(&tint)?;
                    } else {
                        let _ = backdrop_layer.SetIsVisible(false);
                    }

                    let foreground = compositor.CreateSpriteVisual()?;
                    let brush = compositor.CreateSurfaceBrushWithSurface(&surface)?;
                    brush.SetStretch(CompositionStretch::None)?;
                    brush.SetHorizontalAlignmentRatio(0.0)?;
                    brush.SetVerticalAlignmentRatio(0.0)?;
                    foreground.SetBrush(&brush)?;
                    let children = root.Children()?;
                    children.InsertAtTop(&backdrop_layer)?;
                    children.InsertAtTop(&foreground)?;
                    target.SetRoot(&root)?;
                    Ok(CompVisuals {
                        root,
                        backdrop_layer,
                        tint_brush,
                        geometry,
                        foreground,
                        supports_host_backdrop,
                    })
                })();
                match build_visuals {
                    Ok(visuals) => Ok(CompBundle {
                        target,
                        visuals,
                        surface,
                        graphics,
                    }),
                    Err(err) => {
                        let _ = target.SetRoot(None::<&Visual>);
                        let _ = target.Close();
                        Err(err)
                    }
                }
            })();
            let CompBundle {
                target,
                visuals:
                    CompVisuals {
                        root,
                        backdrop_layer,
                        tint_brush,
                        geometry,
                        foreground,
                        supports_host_backdrop,
                    },
                surface,
                graphics,
            } = match init {
                Ok(bundle) => bundle,
                Err(err) => {
                    let _ = compositor.Close();
                    return Err(err);
                }
            };
            let write_init = (|| -> Result<TextFormats> {
                let locale_w = crate::i18n::bcp47_wide();
                let rtl = crate::i18n::is_rtl();
                let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
                let make_format = |weight: DWRITE_FONT_WEIGHT,
                                   size: f32,
                                   align: Option<DWRITE_TEXT_ALIGNMENT>,
                                   wrap: DWRITE_WORD_WRAPPING,
                                   ellipsis: bool|
                 -> Result<IDWriteTextFormat> {
                    let fmt = write.CreateTextFormat(
                        w!("Segoe UI Variable"),
                        None,
                        weight,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        size,
                        windows::core::PCWSTR(locale_w.as_ptr()),
                    )?;
                    if let Some(a) = align {
                        fmt.SetTextAlignment(a)?;
                    }
                    fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                    fmt.SetWordWrapping(wrap)?;
                    if rtl {
                        let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                    }
                    if ellipsis {
                        let sign = write.CreateEllipsisTrimmingSign(&fmt)?;
                        fmt.SetTrimming(
                            &DWRITE_TRIMMING {
                                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                                delimiter: 0,
                                delimiterCount: 0,
                            },
                            &sign,
                        )?;
                    }
                    Ok(fmt)
                };
                let format = make_format(
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    12.0,
                    Some(DWRITE_TEXT_ALIGNMENT_CENTER),
                    DWRITE_WORD_WRAPPING_NO_WRAP,
                    true,
                )?;
                let hub_format = make_format(
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    11.5,
                    Some(DWRITE_TEXT_ALIGNMENT_CENTER),
                    DWRITE_WORD_WRAPPING_NO_WRAP,
                    true,
                )?;
                let menu_format = make_format(
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    13.0,
                    None,
                    DWRITE_WORD_WRAPPING_NO_WRAP,
                    true,
                )?;
                let menu_info_format = make_format(
                    DWRITE_FONT_WEIGHT_NORMAL,
                    11.5,
                    None,
                    DWRITE_WORD_WRAPPING_NO_WRAP,
                    true,
                )?;
                let pager_format = make_format(
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    12.0,
                    Some(DWRITE_TEXT_ALIGNMENT_CENTER),
                    DWRITE_WORD_WRAPPING_NO_WRAP,
                    true,
                )?;
                let subwheel_format = make_format(
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    11.0,
                    Some(DWRITE_TEXT_ALIGNMENT_CENTER),
                    DWRITE_WORD_WRAPPING_WRAP,
                    true,
                )?;
                let subhub_sub_format = make_format(
                    DWRITE_FONT_WEIGHT_NORMAL,
                    9.5,
                    Some(DWRITE_TEXT_ALIGNMENT_CENTER),
                    DWRITE_WORD_WRAPPING_NO_WRAP,
                    false,
                )?;
                Ok(TextFormats {
                    format,
                    hub_format,
                    subwheel_format,
                    subhub_sub_format,
                    menu_format,
                    menu_info_format,
                    pager_format,
                })
            })();
            let TextFormats {
                format,
                hub_format,
                subwheel_format,
                subhub_sub_format,
                menu_format,
                menu_info_format,
                pager_format,
            } = match write_init {
                Ok(formats) => formats,
                Err(err) => {
                    let _ = target.SetRoot(None::<&Visual>);
                    let _ = target.Close();
                    let _ = compositor.Close();
                    return Err(err);
                }
            };
            Ok(Self {
                hwnd,
                target,
                compositor,
                root,
                backdrop_layer,
                tint_brush,
                geometry,
                surface,
                _graphics: graphics,
                foreground,
                factory,
                stroke_round,
                format,
                hub_format,
                subwheel_format,
                subhub_sub_format,
                menu_format,
                menu_info_format,
                pager_format,
                dimensions: (1, 1, false, 96),
                supports_host_backdrop,
                host_backdrop_on: supports_host_backdrop,
                backdrop_visible: supports_host_backdrop,
                last_tint: None,
                wheel_cache: None,
            })
        }
    }

    fn ease_out_smooth(&self) -> Result<CubicBezierEasingFunction> {
        self.compositor.CreateCubicBezierEasingFunction(
            Vector2 { X: 0.16, Y: 1.0 },
            Vector2 { X: 0.3, Y: 1.0 },
        )
    }

    fn ease_out_dissolve(&self) -> Result<CubicBezierEasingFunction> {
        self.compositor.CreateCubicBezierEasingFunction(
            Vector2 { X: 0.22, Y: 1.0 },
            Vector2 { X: 0.36, Y: 1.0 },
        )
    }

    fn ease_in_out_smooth(&self) -> Result<CubicBezierEasingFunction> {
        self.compositor
            .CreateCubicBezierEasingFunction(Vector2 { X: 0.4, Y: 0.0 }, Vector2 { X: 0.2, Y: 1.0 })
    }

    pub(super) fn reset_visual_transform(&self) {
        let _ = self.root.StopAnimation(windows::core::h!("Opacity"));
        let _ = self.root.StopAnimation(windows::core::h!("Scale"));
        let _ = self.root.StopAnimation(windows::core::h!("Offset"));
        let _ = self.geometry.StopAnimation(windows::core::h!("Offset"));
        let _ = self.geometry.StopAnimation(windows::core::h!("Size"));
        let _ = self.root.SetOpacity(1.0);
        let _ = self.root.SetScale(Vector3 {
            X: 1.0,
            Y: 1.0,
            Z: 1.0,
        });
        let _ = self.root.SetOffset(Vector3 {
            X: 0.0,
            Y: 0.0,
            Z: 0.0,
        });
        let _ = self.geometry.SetOffset(Vector2 { X: 0.0, Y: 0.0 });
        let _ = self.geometry.SetSize(Vector2 {
            X: self.dimensions.0.max(1) as f32,
            Y: self.dimensions.1.max(1) as f32,
        });
    }

    pub(super) fn animate_open(&self, width: i32, height: i32, vertical: bool) -> Result<()> {
        let ease = self.ease_out_smooth()?;
        let _ = self.geometry.StopAnimation(windows::core::h!("Offset"));
        let _ = self.geometry.StopAnimation(windows::core::h!("Size"));
        let _ = self.geometry.SetOffset(Vector2 { X: 0.0, Y: 0.0 });
        let _ = self.geometry.SetSize(Vector2 {
            X: width.max(1) as f32,
            Y: height.max(1) as f32,
        });
        self.root.SetCenterPoint(Vector3 {
            X: width.max(1) as f32 * 0.5,
            Y: height.max(1) as f32 * 0.5,
            Z: 0.0,
        })?;
        let opacity = self.compositor.CreateScalarKeyFrameAnimation()?;
        opacity.InsertKeyFrame(0.0, 0.0)?;
        opacity.InsertKeyFrameWithEasingFunction(1.0, 1.0, &ease)?;
        opacity.SetDuration(TimeSpan {
            Duration: 2_000_000,
        })?;
        let scale = self.compositor.CreateVector3KeyFrameAnimation()?;
        scale.InsertKeyFrame(
            0.0,
            Vector3 {
                X: 0.88,
                Y: 0.88,
                Z: 1.0,
            },
        )?;
        scale.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector3 {
                X: 1.0,
                Y: 1.0,
                Z: 1.0,
            },
            &ease,
        )?;
        scale.SetDuration(TimeSpan {
            Duration: 2_200_000,
        })?;
        let offset = self.compositor.CreateVector3KeyFrameAnimation()?;
        offset.InsertKeyFrame(
            0.0,
            Vector3 {
                X: 0.0,
                Y: if vertical { 0.0 } else { 8.0 },
                Z: 0.0,
            },
        )?;
        offset.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector3 {
                X: 0.0,
                Y: 0.0,
                Z: 0.0,
            },
            &ease,
        )?;
        offset.SetDuration(TimeSpan {
            Duration: 2_200_000,
        })?;
        self.root
            .StartAnimation(windows::core::h!("Opacity"), &opacity)?;
        self.root
            .StartAnimation(windows::core::h!("Scale"), &scale)?;
        self.root
            .StartAnimation(windows::core::h!("Offset"), &offset)
    }

    /// Smoothly expands the unified glass rounded-rectangle clip from the anchored toolbar bounds
    /// to the full expanded panel bounds so the menu glides out directly from the bar.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn animate_panel_expand(
        &self,
        from_x: f32,
        from_y: f32,
        from_w: f32,
        from_h: f32,
        to_w: f32,
        to_h: f32,
    ) -> Result<()> {
        let ease = self.ease_out_smooth()?;
        let _ = self.root.StopAnimation(windows::core::h!("Opacity"));
        let _ = self.root.StopAnimation(windows::core::h!("Scale"));
        let _ = self.root.StopAnimation(windows::core::h!("Offset"));
        let _ = self.root.SetOpacity(1.0);
        let _ = self.root.SetScale(Vector3 {
            X: 1.0,
            Y: 1.0,
            Z: 1.0,
        });
        let _ = self.root.SetOffset(Vector3 {
            X: 0.0,
            Y: 0.0,
            Z: 0.0,
        });

        let offset = self.compositor.CreateVector2KeyFrameAnimation()?;
        offset.InsertKeyFrame(
            0.0,
            Vector2 {
                X: from_x,
                Y: from_y,
            },
        )?;
        offset.InsertKeyFrameWithEasingFunction(1.0, Vector2 { X: 0.0, Y: 0.0 }, &ease)?;
        offset.SetDuration(TimeSpan {
            Duration: 2_100_000,
        })?;

        let size = self.compositor.CreateVector2KeyFrameAnimation()?;
        size.InsertKeyFrame(
            0.0,
            Vector2 {
                X: from_w.max(1.0),
                Y: from_h.max(1.0),
            },
        )?;
        size.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector2 {
                X: to_w.max(1.0),
                Y: to_h.max(1.0),
            },
            &ease,
        )?;
        size.SetDuration(TimeSpan {
            Duration: 2_100_000,
        })?;

        self.geometry
            .StartAnimation(windows::core::h!("Offset"), &offset)?;
        self.geometry
            .StartAnimation(windows::core::h!("Size"), &size)
    }

    /// Smoothly retracts the expanded panel back into the anchored toolbar bounds before resizing.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn animate_panel_collapse(
        &self,
        from_w: f32,
        from_h: f32,
        to_x: f32,
        to_y: f32,
        to_w: f32,
        to_h: f32,
    ) -> Result<()> {
        let ease = self.ease_in_out_smooth()?;
        let offset = self.compositor.CreateVector2KeyFrameAnimation()?;
        offset.InsertKeyFrame(0.0, Vector2 { X: 0.0, Y: 0.0 })?;
        offset.InsertKeyFrameWithEasingFunction(1.0, Vector2 { X: to_x, Y: to_y }, &ease)?;
        offset.SetDuration(TimeSpan {
            Duration: 1_750_000,
        })?;

        let size = self.compositor.CreateVector2KeyFrameAnimation()?;
        size.InsertKeyFrame(
            0.0,
            Vector2 {
                X: from_w.max(1.0),
                Y: from_h.max(1.0),
            },
        )?;
        size.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector2 {
                X: to_w.max(1.0),
                Y: to_h.max(1.0),
            },
            &ease,
        )?;
        size.SetDuration(TimeSpan {
            Duration: 1_750_000,
        })?;

        self.geometry
            .StartAnimation(windows::core::h!("Offset"), &offset)?;
        self.geometry
            .StartAnimation(windows::core::h!("Size"), &size)
    }

    pub(super) fn animate_wheel_expand(&self, width: i32, height: i32) -> Result<()> {
        let ease = self.ease_out_smooth()?;
        let _ = self.root.StopAnimation(windows::core::h!("Offset"));
        let _ = self.root.SetOffset(Vector3 {
            X: 0.0,
            Y: 0.0,
            Z: 0.0,
        });
        self.root.SetCenterPoint(Vector3 {
            X: width.max(1) as f32 * 0.5,
            Y: height.max(1) as f32 * 0.5,
            Z: 0.0,
        })?;
        let opacity = self.compositor.CreateScalarKeyFrameAnimation()?;
        opacity.InsertKeyFrame(0.0, 0.0)?;
        opacity.InsertKeyFrameWithEasingFunction(1.0, 1.0, &ease)?;
        opacity.SetDuration(TimeSpan {
            Duration: 1_850_000,
        })?;
        let scale = self.compositor.CreateVector3KeyFrameAnimation()?;
        scale.InsertKeyFrame(
            0.0,
            Vector3 {
                X: 0.78,
                Y: 0.78,
                Z: 1.0,
            },
        )?;
        scale.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector3 {
                X: 1.0,
                Y: 1.0,
                Z: 1.0,
            },
            &ease,
        )?;
        scale.SetDuration(TimeSpan {
            Duration: 2_100_000,
        })?;
        self.root
            .StartAnimation(windows::core::h!("Opacity"), &opacity)?;
        self.root.StartAnimation(windows::core::h!("Scale"), &scale)
    }

    pub(super) fn animate_wheel_collapse(&self, width: i32, height: i32) -> Result<()> {
        let ease = self.ease_in_out_smooth()?;
        self.root.SetCenterPoint(Vector3 {
            X: width.max(1) as f32 * 0.5,
            Y: height.max(1) as f32 * 0.5,
            Z: 0.0,
        })?;
        let opacity = self.compositor.CreateScalarKeyFrameAnimation()?;
        opacity.InsertKeyFrame(0.0, 1.0)?;
        opacity.InsertKeyFrameWithEasingFunction(1.0, 0.0, &ease)?;
        opacity.SetDuration(TimeSpan {
            Duration: 1_400_000,
        })?;
        let scale = self.compositor.CreateVector3KeyFrameAnimation()?;
        scale.InsertKeyFrame(
            0.0,
            Vector3 {
                X: 1.0,
                Y: 1.0,
                Z: 1.0,
            },
        )?;
        scale.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector3 {
                X: 0.80,
                Y: 0.80,
                Z: 1.0,
            },
            &ease,
        )?;
        scale.SetDuration(TimeSpan {
            Duration: 1_400_000,
        })?;
        self.root
            .StartAnimation(windows::core::h!("Opacity"), &opacity)?;
        self.root.StartAnimation(windows::core::h!("Scale"), &scale)
    }

    pub(super) fn animate_close(&self, width: i32, height: i32, vertical: bool) -> Result<()> {
        let ease = self.ease_out_dissolve()?;
        self.root.SetCenterPoint(Vector3 {
            X: width.max(1) as f32 * 0.5,
            Y: height.max(1) as f32 * 0.5,
            Z: 0.0,
        })?;
        let opacity = self.compositor.CreateScalarKeyFrameAnimation()?;
        opacity.InsertKeyFrame(0.0, 1.0)?;
        opacity.InsertKeyFrameWithEasingFunction(1.0, 0.0, &ease)?;
        opacity.SetDuration(TimeSpan {
            Duration: 2_600_000,
        })?;
        let scale = self.compositor.CreateVector3KeyFrameAnimation()?;
        scale.InsertKeyFrame(
            0.0,
            Vector3 {
                X: 1.0,
                Y: 1.0,
                Z: 1.0,
            },
        )?;
        scale.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector3 {
                X: 0.90,
                Y: 0.90,
                Z: 1.0,
            },
            &ease,
        )?;
        scale.SetDuration(TimeSpan {
            Duration: 2_600_000,
        })?;
        let offset = self.compositor.CreateVector3KeyFrameAnimation()?;
        offset.InsertKeyFrame(
            0.0,
            Vector3 {
                X: 0.0,
                Y: 0.0,
                Z: 0.0,
            },
        )?;
        offset.InsertKeyFrameWithEasingFunction(
            1.0,
            Vector3 {
                X: 0.0,
                Y: if vertical { 0.0 } else { 6.0 },
                Z: 0.0,
            },
            &ease,
        )?;
        offset.SetDuration(TimeSpan {
            Duration: 2_600_000,
        })?;
        self.root
            .StartAnimation(windows::core::h!("Opacity"), &opacity)?;
        self.root
            .StartAnimation(windows::core::h!("Scale"), &scale)?;
        self.root
            .StartAnimation(windows::core::h!("Offset"), &offset)
    }

    pub(super) fn detach(self) {
        // Explicit ownership consumption; Drop releases target root, target, and compositor.
        drop(self);
    }

    pub(super) fn draw(&mut self, toolbar: &Surface, width: i32, height: i32) -> Result<()> {
        if width <= 0 || height <= 0 {
            return Ok(());
        }
        let scale = toolbar.dpi as f32 / 96.0;
        let circular = toolbar.is_circular();
        let preset = super::menu::active_theme();
        let custom_opacity = super::menu::custom_glass_opacity();
        let use_backdrop = self.supports_host_backdrop
            && !toolbar.high_contrast
            && toolbar.transparent
            && theme_wants_backdrop(preset, custom_opacity);
        let ts = resolve_active_theme_surface(
            self.supports_host_backdrop && !toolbar.high_contrast,
            toolbar.transparent,
        );
        if self.supports_host_backdrop && self.host_backdrop_on != use_backdrop {
            let flag = i32::from(use_backdrop);
            // SAFETY: Toggles DWM host backdrop attribute solely on our owned popup HWND.
            let _ = unsafe {
                DwmSetWindowAttribute(
                    self.hwnd,
                    DWMWA_USE_HOSTBACKDROPBRUSH,
                    (&flag as *const i32).cast(),
                    size_of::<i32>() as u32,
                )
            };
            self.host_backdrop_on = use_backdrop;
        }
        if self.backdrop_visible != use_backdrop {
            let _ = self.backdrop_layer.SetIsVisible(use_backdrop);
            self.backdrop_visible = use_backdrop;
        }
        if use_backdrop {
            let tint_color = backdrop_tint_from_surface(&ts, circular);
            if self.last_tint != Some(tint_color) {
                let _ = self.tint_brush.SetColor(tint_color);
                self.last_tint = Some(tint_color);
            }
        }
        if self.dimensions != (width, height, circular, toolbar.dpi) {
            if self.dimensions.0 != width || self.dimensions.1 != height {
                self.surface.Resize(SizeInt32 {
                    Width: width,
                    Height: height,
                })?;
            }
            let size = Vector2 {
                X: width as f32,
                Y: height as f32,
            };
            let _ = self.geometry.StopAnimation(windows::core::h!("Offset"));
            let _ = self.geometry.StopAnimation(windows::core::h!("Size"));
            self.foreground.SetSize(size)?;
            self.geometry.SetOffset(Vector2 { X: 0.0, Y: 0.0 })?;
            self.geometry.SetSize(size)?;
            self.geometry.SetCornerRadius(Vector2 {
                X: if circular {
                    width as f32 / 2.0
                } else {
                    14.0 * scale
                },
                Y: if circular {
                    height as f32 / 2.0
                } else {
                    14.0 * scale
                },
            })?;
            self.dimensions = (width, height, circular, toolbar.dpi);
        }
        let logical_w = width as f32 / scale;
        let logical_h = height as f32 / scale;
        let desired_wheel = if toolbar.is_radial_subwheel() {
            let count = toolbar.subwheel_slot_count();
            let outer_r = (logical_w.min(logical_h) * 0.5).max(1.0);
            let inner_r = (outer_r * 0.33).round();
            (count >= 1).then_some((inner_r, count))
        } else if toolbar.is_wheel() {
            let (inner_r, _) = toolbar.wheel_radii();
            let count = toolbar.actions.len();
            (count >= 2).then_some((inner_r, count))
        } else {
            None
        };
        if let Some((inner_r, count)) = desired_wheel {
            let key = (
                logical_w.to_bits(),
                logical_h.to_bits(),
                inner_r.to_bits(),
                count,
            );
            if self.wheel_cache.as_ref().is_none_or(|c| c.key != key) {
                self.wheel_cache =
                    WheelGeometryCache::build(&self.factory, logical_w, logical_h, inner_r, count);
            }
        } else {
            self.wheel_cache = None;
        }
        let interop: ICompositionDrawingSurfaceInterop = self.surface.cast()?;
        let mut offset = POINT::default();
        // SAFETY: BeginDraw owns the temporary device context until EndDraw.
        unsafe {
            let dc: ID2D1DeviceContext = interop.BeginDraw(None, &mut offset)?;
            let result = self.draw_contents(
                &dc,
                toolbar,
                scale,
                logical_w,
                logical_h,
                offset,
                use_backdrop,
                &ts,
            );
            let finish = interop.EndDraw();
            result.and(finish)
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_contents(
        &self,
        dc: &ID2D1DeviceContext,
        toolbar: &Surface,
        scale: f32,
        logical_w: f32,
        logical_h: f32,
        offset: POINT,
        use_backdrop: bool,
        ts: &ThemeSurface,
    ) -> Result<()> {
        let light = toolbar.light;
        let high_contrast = toolbar.high_contrast;
        let hc_window = if high_contrast {
            // SAFETY: Reads standard Windows High Contrast system colors.
            colorref_to_d2d(COLORREF(unsafe { GetSysColor(COLOR_WINDOW) }), 1.0)
        } else {
            D2D1_COLOR_F::default()
        };
        let hc_highlight_text = if high_contrast {
            // SAFETY: Reads standard Windows High Contrast highlight text color.
            colorref_to_d2d(COLORREF(unsafe { GetSysColor(COLOR_HIGHLIGHTTEXT) }), 1.0)
        } else {
            D2D1_COLOR_F::default()
        };
        let ink_enabled = if high_contrast {
            // SAFETY: Reads standard Windows High Contrast text color.
            colorref_to_d2d(COLORREF(unsafe { GetSysColor(COLOR_WINDOWTEXT) }), 1.0)
        } else {
            ts.ink
        };
        let ink_disabled = if high_contrast {
            // SAFETY: Reads standard Windows High Contrast disabled text color.
            colorref_to_d2d(COLORREF(unsafe { GetSysColor(COLOR_GRAYTEXT) }), 1.0)
        } else {
            ts.disabled_ink
        };
        let confirmed_ink = if high_contrast {
            ink_enabled
        } else {
            ts.confirmed_ink
        };
        let hover_fill = if high_contrast {
            // SAFETY: Reads standard Windows High Contrast selection highlight color.
            colorref_to_d2d(COLORREF(unsafe { GetSysColor(COLOR_HIGHLIGHT) }), 1.0)
        } else {
            ts.hover
        };
        // SAFETY: The caller owns an active drawing surface and all drawing data lives through each call.
        unsafe {
            dc.SetTransform(&Matrix3x2 {
                M11: scale,
                M22: scale,
                M31: offset.x as f32,
                M32: offset.y as f32,
                ..Default::default()
            });
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            dc.Clear(Some(&D2D1_COLOR_F::default()));
            let brush = dc.CreateSolidColorBrush(&ink_enabled, None)?;
            if toolbar.is_radial_subwheel() {
                draw_subwheel(
                    dc,
                    &self.factory,
                    self.wheel_cache.as_ref(),
                    &brush,
                    &self.stroke_round,
                    &self.subwheel_format,
                    &self.hub_format,
                    &self.subhub_sub_format,
                    toolbar,
                    logical_w,
                    logical_h,
                    ts,
                    high_contrast,
                );
                return Ok(());
            }
            let wheel_mode = toolbar.is_wheel();
            let wheel_only = toolbar.is_circular();
            if !wheel_only {
                let outer_box = D2D1_ROUNDED_RECT {
                    rect: rect(0.0, 0.0, logical_w.max(1.0), logical_h.max(1.0)),
                    radiusX: 14.0,
                    radiusY: 14.0,
                };
                if !use_backdrop {
                    let bg = if high_contrast { hc_window } else { ts.surface };
                    brush.SetColor(&bg);
                    dc.FillRoundedRectangle(&outer_box, &brush);
                } else if !high_contrast && ts.sheen.a > 0.0 {
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: ts.sheen,
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: D2D1_COLOR_F {
                                r: ts.sheen.r,
                                g: ts.sheen.g,
                                b: ts.sheen.b,
                                a: 0.0,
                            },
                        },
                    ];
                    if let Ok(collection) = ID2D1RenderTarget::CreateGradientStopCollection(
                        dc,
                        &stops,
                        D2D1_GAMMA_2_2,
                        D2D1_EXTEND_MODE_CLAMP,
                    ) {
                        let sheen_h = (logical_h * 0.42).clamp(18.0, 44.0);
                        if let Ok(grad) = dc.CreateLinearGradientBrush(
                            &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                                startPoint: Vector2 { X: 0.0, Y: 0.0 },
                                endPoint: Vector2 { X: 0.0, Y: sheen_h },
                            },
                            None,
                            &collection,
                        ) {
                            dc.FillRoundedRectangle(&outer_box, &grad);
                        }
                    }
                }
                let rim_color = if high_contrast { ink_enabled } else { ts.rim };
                brush.SetColor(&rim_color);
                dc.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            0.5,
                            0.5,
                            (logical_w - 0.5).max(1.0),
                            (logical_h - 0.5).max(1.0),
                        ),
                        radiusX: 13.5,
                        radiusY: 13.5,
                    },
                    &brush,
                    1.0,
                    None,
                );
                if let Some(divider) = toolbar.panel_divider() {
                    brush.SetColor(&if high_contrast {
                        ink_enabled
                    } else if light {
                        rgba(0.0, 0.0, 0.0, 0.10)
                    } else {
                        rgba(1.0, 1.0, 1.0, 0.12)
                    });
                    let (start, end) = match divider {
                        PanelDivider::Horizontal(div_y) => (
                            Vector2 { X: 10.0, Y: div_y },
                            Vector2 {
                                X: (logical_w - 10.0).max(10.0),
                                Y: div_y,
                            },
                        ),
                        PanelDivider::Vertical(div_x) => (
                            Vector2 { X: div_x, Y: 10.0 },
                            Vector2 {
                                X: div_x,
                                Y: (logical_h - 10.0).max(10.0),
                            },
                        ),
                    };
                    dc.DrawLine(start, end, &brush, 1.0, None);
                }
            }
            if wheel_mode {
                let (inner_r, _) = toolbar.wheel_radii();
                let center = Vector2 {
                    X: logical_w * 0.5,
                    Y: logical_h * 0.5,
                };
                let outer_r = (logical_w.min(logical_h) * 0.5).max(1.0);
                let count = toolbar.actions.len();
                let gap = 4.5_f32;
                let wedge_outer = (outer_r - 1.5).max(inner_r + 4.0);
                let wedge_inner = inner_r + 2.0;
                let opened_action = toolbar.panel_action();
                let wp = WheelPalette::resolve(
                    ts,
                    high_contrast,
                    hc_window,
                    hover_fill,
                    hc_highlight_text,
                    ink_enabled,
                );
                for (index, action) in toolbar.actions.iter().copied().enumerate() {
                    let enabled = toolbar.enabled.contains(&action);
                    let confirmed = action == Action::Copy && toolbar.copied_until.is_some();
                    let hovered = toolbar.hover == Some(action) && enabled;
                    let selected_panel = opened_action == Some(action) && toolbar.hover.is_none();
                    let highlighted = hovered || selected_panel;
                    let cached_wedge = self
                        .wheel_cache
                        .as_ref()
                        .and_then(|cache| cache.wedges.get(index));
                    let fallback_wedge = if cached_wedge.is_none() {
                        create_wedge(
                            &self.factory,
                            center,
                            wedge_inner,
                            wedge_outer,
                            index,
                            count,
                            gap,
                        )
                        .ok()
                    } else {
                        None
                    };
                    if let Some(wedge) = cached_wedge.or(fallback_wedge.as_ref()) {
                        let fill = if high_contrast {
                            if highlighted {
                                wp.hover_wedge
                            } else {
                                wp.base_wedge
                            }
                        } else if confirmed {
                            wp.confirmed_wedge
                        } else if highlighted {
                            wp.hover_wedge
                        } else if !enabled {
                            wp.empty_wedge
                        } else {
                            wp.base_wedge
                        };
                        brush.SetColor(&fill);
                        dc.FillGeometry(wedge, &brush, None);
                        brush.SetColor(&if highlighted { wp.rim_hover } else { wp.rim });
                        dc.DrawGeometry(wedge, &brush, 1.0, None);
                    }
                    if highlighted || confirmed {
                        let cached_arc = self
                            .wheel_cache
                            .as_ref()
                            .and_then(|cache| cache.arcs.get(index));
                        let fallback_arc = if cached_arc.is_none() {
                            create_outer_arc(
                                &self.factory,
                                center,
                                wedge_outer - 1.2,
                                index,
                                count,
                                gap,
                            )
                            .ok()
                        } else {
                            None
                        };
                        if let Some(arc) = cached_arc.or(fallback_arc.as_ref()) {
                            brush.SetColor(&if confirmed {
                                wp.arc_confirmed
                            } else {
                                wp.arc_hover
                            });
                            dc.DrawGeometry(arc, &brush, 2.8, Some(&self.stroke_round));
                        }
                    }
                }
                let hub_r = (inner_r - 2.5).max(8.0);
                let hub = D2D1_ELLIPSE {
                    point: center,
                    radiusX: hub_r,
                    radiusY: hub_r,
                };
                let hub_active = toolbar
                    .hover
                    .or_else(|| toolbar.copied_until.is_some().then_some(Action::Copy))
                    .or(opened_action);
                let hub_confirmed =
                    hub_active == Some(Action::Copy) && toolbar.copied_until.is_some();
                brush.SetColor(&if !high_contrast && hub_confirmed {
                    wp.confirmed_wedge
                } else {
                    wp.hub_fill
                });
                dc.FillEllipse(&hub, &brush);
                brush.SetColor(&if !high_contrast && hub_confirmed {
                    wp.arc_confirmed
                } else {
                    wp.hub_rim
                });
                dc.DrawEllipse(&hub, &brush, 1.0, None);
                if should_draw_hub_emblem(crate::menu::Preference::Size.get(), hub_active.is_some())
                {
                    let emblem = if hub_confirmed {
                        confirmed_ink
                    } else if high_contrast || hub_active.is_some() {
                        ink_enabled
                    } else {
                        ts.emblem_ink
                    };
                    let k = (hub_r * 0.92 / 12.0).clamp(0.45, 20.0 / 19.0);
                    if !high_contrast && !hub_confirmed && ts.text_shadow.a > 0.0 {
                        draw_app_emblem(
                            dc,
                            &brush,
                            &self.stroke_round,
                            center.X - 12.0 * k,
                            center.Y - 12.0 * k + 1.0,
                            k,
                            1.35,
                            ts.text_shadow,
                        );
                    }
                    draw_app_emblem(
                        dc,
                        &brush,
                        &self.stroke_round,
                        center.X - 12.0 * k,
                        center.Y - 12.0 * k,
                        k,
                        1.35,
                        emblem,
                    );
                } else if let Some(active) = hub_active {
                    let confirmed = active == Action::Copy && toolbar.copied_until.is_some();
                    let hub_box = rect(
                        center.X - hub_r + 5.0,
                        center.Y - hub_r + 4.0,
                        center.X + hub_r - 5.0,
                        center.Y + hub_r - 4.0,
                    );
                    let hub_fg = if confirmed {
                        confirmed_ink
                    } else {
                        ink_enabled
                    };
                    crate::i18n::with_wide(active.label_key(confirmed), |hub_label| {
                        if !high_contrast && ts.text_shadow.a > 0.0 {
                            brush.SetColor(&ts.text_shadow);
                            dc.DrawText(
                                hub_label,
                                &self.hub_format,
                                &rect(
                                    hub_box.left,
                                    hub_box.top + 1.0,
                                    hub_box.right,
                                    hub_box.bottom + 1.0,
                                ),
                                &brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                DWRITE_MEASURING_MODE_NATURAL,
                            );
                        }
                        brush.SetColor(&hub_fg);
                        dc.DrawText(
                            hub_label,
                            &self.hub_format,
                            &hub_box,
                            &brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                }
            }
            let wheel_label_w = if wheel_mode {
                let (inner_r, _) = toolbar.wheel_radii();
                let outer_r = (logical_w.min(logical_h) * 0.5).max(1.0);
                main_wheel_label_width(inner_r, outer_r, toolbar.actions.len(), toolbar.content)
            } else {
                0.0
            };
            for (index, action) in toolbar.actions.iter().copied().enumerate() {
                let (left, top, cell_w, cell_h) = toolbar.cell_rect(index);
                let (left, top, cell_w, cell_h) =
                    (left as f32, top as f32, cell_w as f32, cell_h as f32);
                let enabled = toolbar.enabled.contains(&action);
                let confirmed = action == Action::Copy && toolbar.copied_until.is_some();
                let active_highlight = enabled
                    && (toolbar.hover == Some(action)
                        || (toolbar.panel_action() == Some(action) && toolbar.hover.is_none()));
                let item_highlight = !confirmed && active_highlight;
                let hc_on_highlight = high_contrast
                    && if wheel_mode {
                        active_highlight
                    } else {
                        item_highlight
                    };
                if !wheel_mode && (item_highlight || (!high_contrast && confirmed)) {
                    let (hl_rect, hl_radius) = if toolbar.is_vertical() {
                        (
                            rect(left, top + 1.0, left + cell_w, top + cell_h - 1.0),
                            8.0,
                        )
                    } else {
                        let inset = if cell_h >= 60.0 { 5.0 } else { 4.0 };
                        (
                            rect(
                                left + 2.0,
                                top + inset,
                                left + cell_w - 2.0,
                                top + cell_h - inset,
                            ),
                            9.0,
                        )
                    };
                    brush.SetColor(&if !high_contrast && confirmed {
                        ts.confirmed
                    } else {
                        hover_fill
                    });
                    dc.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: hl_rect,
                            radiusX: hl_radius,
                            radiusY: hl_radius,
                        },
                        &brush,
                    );
                }
                let fg_color = if hc_on_highlight {
                    hc_highlight_text
                } else if confirmed {
                    confirmed_ink
                } else if item_highlight {
                    ts.active_ink
                } else if enabled {
                    ink_enabled
                } else {
                    ink_disabled
                };
                let draw_shadow = !high_contrast && !item_highlight && ts.text_shadow.a > 0.0;
                brush.SetColor(&fg_color);
                let vertical_list = toolbar.is_vertical_list();
                let vertical_stack = toolbar.is_vertical() && !vertical_list;
                let rtl = crate::i18n::is_rtl();
                let icon_scale = if vertical_list && toolbar.content == 0 {
                    0.85_f32
                } else if vertical_list && toolbar.content == 1 {
                    0.95_f32
                } else {
                    1.0_f32
                };
                let icon_dim = 20.0 * icon_scale;
                let icon_x = if vertical_list && toolbar.content == 0 {
                    if rtl {
                        left + cell_w - 10.0 - icon_dim
                    } else {
                        left + 10.0
                    }
                } else {
                    left + (cell_w - icon_dim) * 0.5
                };
                let icon_y = if toolbar.content == 1 || (vertical_list && toolbar.content == 0) {
                    (cell_h - icon_dim) * 0.5
                } else if vertical_stack {
                    7.0
                } else if wheel_mode {
                    9.0
                } else {
                    11.0
                };
                if toolbar.content != 2 {
                    let stroke_w = if icon_scale < 1.0 { 1.45 } else { 1.55 };
                    if draw_shadow {
                        brush.SetColor(&ts.text_shadow);
                        for path in icon_paths(action, confirmed) {
                            for segment in path.windows(2) {
                                let point = |(x, y): (i32, i32)| Vector2 {
                                    X: icon_x + x as f32 * icon_scale,
                                    Y: top + icon_y + y as f32 * icon_scale + 1.0,
                                };
                                dc.DrawLine(
                                    point(segment[0]),
                                    point(segment[1]),
                                    &brush,
                                    stroke_w,
                                    Some(&self.stroke_round),
                                );
                            }
                        }
                        brush.SetColor(&fg_color);
                    }
                    for path in icon_paths(action, confirmed) {
                        for segment in path.windows(2) {
                            let point = |(x, y): (i32, i32)| Vector2 {
                                X: icon_x + x as f32 * icon_scale,
                                Y: top + icon_y + y as f32 * icon_scale,
                            };
                            dc.DrawLine(
                                point(segment[0]),
                                point(segment[1]),
                                &brush,
                                stroke_w,
                                Some(&self.stroke_round),
                            );
                        }
                    }
                }
                if toolbar.content != 1 {
                    let (text_left, text_top, text_right, text_bottom, fmt) = if vertical_list {
                        let (l, r) = if toolbar.content == 2 {
                            (left + 12.0, left + cell_w - 12.0)
                        } else if rtl {
                            (left + 10.0, left + cell_w - 35.0)
                        } else {
                            (left + 35.0, left + cell_w - 10.0)
                        };
                        (l, top, r, top + cell_h, &self.menu_format)
                    } else {
                        let (t_top, t_bottom) = if toolbar.content == 2 {
                            (0.0, cell_h)
                        } else if vertical_stack {
                            (29.0, 51.0)
                        } else if wheel_mode {
                            (31.0, 53.0)
                        } else {
                            (34.0, 57.0)
                        };
                        let (t_left, t_right) = if wheel_mode {
                            let cx = left + cell_w * 0.5;
                            (cx - wheel_label_w * 0.5, cx + wheel_label_w * 0.5)
                        } else {
                            (left + 4.0, left + cell_w - 4.0)
                        };
                        (t_left, top + t_top, t_right, top + t_bottom, &self.format)
                    };
                    crate::i18n::with_wide(action.label_key(confirmed), |label| {
                        if draw_shadow {
                            brush.SetColor(&ts.text_shadow);
                            dc.DrawText(
                                label,
                                fmt,
                                &rect(text_left, text_top + 1.0, text_right, text_bottom + 1.0),
                                &brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                DWRITE_MEASURING_MODE_NATURAL,
                            );
                            brush.SetColor(&fg_color);
                        }
                        dc.DrawText(
                            label,
                            fmt,
                            &rect(text_left, text_top, text_right, text_bottom),
                            &brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                }
            }
            for (row, label, left, top, width, enabled) in toolbar.panel_rows() {
                let (left, top, right) = (left as f32, top as f32, (left + width) as f32);
                let bottom = top + super::ROW_HEIGHT as f32;
                let row_hovered = toolbar
                    .panel
                    .as_ref()
                    .is_some_and(|panel| panel.hover == Some(row));
                if row_hovered {
                    brush.SetColor(&hover_fill);
                    dc.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect(left, top, right, bottom),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &brush,
                    );
                }
                let row_fg = if high_contrast && row_hovered {
                    hc_highlight_text
                } else if enabled || high_contrast {
                    ink_enabled
                } else {
                    ts.info_ink
                };
                let (pad_l, pad_r) = if crate::i18n::is_rtl() {
                    (8.0, 9.0)
                } else {
                    (9.0, 8.0)
                };
                let row_fmt = if enabled {
                    &self.menu_format
                } else {
                    &self.menu_info_format
                };
                let row_box = rect(left + pad_l, top, right - pad_r, bottom);
                if !high_contrast && !row_hovered && ts.text_shadow.a > 0.0 {
                    brush.SetColor(&ts.text_shadow);
                    dc.DrawText(
                        label,
                        row_fmt,
                        &rect(
                            row_box.left,
                            row_box.top + 1.0,
                            row_box.right,
                            row_box.bottom + 1.0,
                        ),
                        &brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                brush.SetColor(&row_fg);
                dc.DrawText(
                    label,
                    row_fmt,
                    &row_box,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            if let Some(pager) = toolbar.panel_pagination() {
                let hovered_hit = toolbar.panel.as_ref().and_then(|panel| panel.hover);
                draw_pagination(
                    dc,
                    &brush,
                    &self.menu_format,
                    &self.pager_format,
                    &pager,
                    hovered_hit,
                    ts,
                    high_contrast,
                );
            }
        }
        Ok(())
    }
}

pub(crate) const fn should_draw_hub_emblem(size_preset: usize, has_active: bool) -> bool {
    size_preset == 4 || !has_active
}

fn create_d3d11_device() -> Result<ID3D11Device> {
    // SAFETY: Creates a BGRA-capable D3D11 device on the UI thread, falling back to WARP if needed.
    unsafe {
        if let Ok(adapters) = CreateDXGIFactory2::<IDXGIFactory6>(DXGI_CREATE_FACTORY_FLAGS(0))
            && let Ok(adapter) = adapters
                .EnumAdapterByGpuPreference::<IDXGIAdapter1>(0, DXGI_GPU_PREFERENCE_MINIMUM_POWER)
        {
            let mut device = None;
            if D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                None,
            )
            .is_ok()
                && let Some(device) = device
            {
                return Ok(device);
            }
        }
        let mut device = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_WARP,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )?;
        device.ok_or_else(|| windows::core::Error::from_hresult(E_FAIL))
    }
}

static HOST_BACKDROP_RUNTIME: AtomicU8 = AtomicU8::new(0);
static WINDOWS11_BUILD: OnceLock<bool> = OnceLock::new();
static TRANSPARENCY_CACHE: AtomicU8 = AtomicU8::new(0);

fn read_transparency_reg() -> bool {
    let mut value = 1_u32;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: RegGetValueW only reads one DWORD into a correctly sized local buffer.
    unsafe {
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut len),
        );
    }
    value != 0
}

pub(crate) fn refresh_transparency_cache() {
    let enabled = read_transparency_reg();
    TRANSPARENCY_CACHE.store(if enabled { 2 } else { 1 }, Ordering::Relaxed);
}

pub(crate) fn reset_host_backdrop_runtime() {
    HOST_BACKDROP_RUNTIME.store(0, Ordering::Relaxed);
}

pub(crate) fn host_backdrop_supported() -> bool {
    match HOST_BACKDROP_RUNTIME.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => *WINDOWS11_BUILD.get_or_init(|| {
            let mut buf = [0_u16; 32];
            let mut bytes = (buf.len() * size_of::<u16>()) as u32;
            // SAFETY: Reads one small Windows version string from HKLM into a local buffer.
            let status = unsafe {
                RegGetValueW(
                    HKEY_LOCAL_MACHINE,
                    w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
                    w!("CurrentBuildNumber"),
                    RRF_RT_REG_SZ,
                    None,
                    Some(buf.as_mut_ptr().cast()),
                    Some(&mut bytes),
                )
            };
            if status != ERROR_SUCCESS {
                return false;
            }
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            String::from_utf16_lossy(&buf[..len])
                .trim()
                .parse::<u32>()
                .is_ok_and(|build| build >= 22000)
        }),
    }
}

pub(crate) fn transparency_enabled() -> bool {
    match TRANSPARENCY_CACHE.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let enabled = read_transparency_reg();
            TRANSPARENCY_CACHE.store(if enabled { 2 } else { 1 }, Ordering::Relaxed);
            enabled
        }
    }
}

fn backdrop_tint_from_surface(ts: &ThemeSurface, wheel_only: bool) -> Color {
    // Keep the full-disk backdrop tint clear on standalone wheels so gaps between wedges stay crisp;
    // each glass material's distinct frosted tint lives inside the individual wedges and center hub.
    if wheel_only {
        return Color {
            A: 0,
            R: 0,
            G: 0,
            B: 0,
        };
    }
    let c = ts.surface;
    Color {
        A: (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
        R: (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        G: (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        B: (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    }
}

#[cfg(test)]
fn backdrop_tint(
    preset: crate::menu::ThemePreset,
    custom_opacity: Option<u8>,
    wheel_only: bool,
) -> Color {
    let ts = crate::ui_common::resolve_theme_surface_for_preset(
        preset,
        custom_opacity,
        true,
        true,
        None,
    );
    backdrop_tint_from_surface(&ts, wheel_only)
}

fn max_box_width_in_circle(label_r: f32, safe_outer: f32, count: usize, half_h: f32) -> f32 {
    let mut limit = f32::MAX;
    let slots = count.max(1);
    for index in 0..slots {
        let angle = std::f64::consts::TAU * index as f64 / slots as f64;
        let (s, c) = angle.sin_cos();
        let s = s.abs() as f32;
        let c = c.abs() as f32;
        let y_reach = c * label_r + half_h;
        let avail_x = (safe_outer * safe_outer - y_reach * y_reach)
            .max(0.0)
            .sqrt()
            - s * label_r;
        limit = limit.min((avail_x * 2.0).max(28.0));
    }
    limit
}

fn main_wheel_label_width(inner_r: f32, outer_r: f32, count: usize, content: usize) -> f32 {
    let label_r = inner_r + (outer_r - inner_r) * 0.54;
    let half_radial = if content == 0 { 22.0 } else { 10.0 };
    let inner_text_r = (label_r - if content == 0 { 22.0 } else { 7.0 }).max(inner_r + 4.0);
    let chord = 2.0 * inner_text_r * (std::f32::consts::PI / count.max(2) as f32).sin() - 6.0;
    let safe_outer = (outer_r - 4.5).max(inner_r + 6.0);
    let circle_cap = max_box_width_in_circle(label_r, safe_outer, count, half_radial);
    chord.min(circle_cap).clamp(28.0, 92.0)
}

fn subwheel_label_box(inner_r: f32, outer_r: f32, count: usize) -> (f32, f32) {
    let label_r = inner_r + (outer_r - inner_r) * 0.54;
    let box_h = ((outer_r - inner_r) * 0.54).clamp(30.0, 48.0);
    let inner_text_r = (label_r - box_h * 0.5).max(inner_r + 4.0);
    let chord = 2.0 * inner_text_r * (std::f32::consts::PI / count.max(2) as f32).sin() - 6.0;
    let safe_outer = (outer_r - 4.5).max(inner_r + 6.0);
    let circle_cap = max_box_width_in_circle(label_r, safe_outer, count, box_h * 0.5);
    (chord.min(circle_cap).clamp(28.0, 92.0), box_h)
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_pagination(
    target: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    left_format: &IDWriteTextFormat,
    center_format: &IDWriteTextFormat,
    pager: &super::PanelPagination,
    hovered: Option<super::PanelHit>,
    ts: &ThemeSurface,
    high_contrast: bool,
) {
    // SAFETY: Called only inside BeginDraw..EndDraw on a live render target.
    unsafe {
        let count_color = if high_contrast {
            colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0)
        } else {
            ts.info_ink
        };
        let page_text: Vec<u16> = pager.page_text.encode_utf16().collect();
        let page_box = rect(
            pager.label_left as f32,
            pager.label_top as f32,
            pager.label_right as f32,
            (pager.label_top + pager.label_height) as f32,
        );
        if !high_contrast && ts.text_shadow.a > 0.0 {
            brush.SetColor(&ts.text_shadow);
            target.DrawText(
                &page_text,
                left_format,
                &rect(
                    page_box.left,
                    page_box.top + 1.0,
                    page_box.right,
                    page_box.bottom + 1.0,
                ),
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        brush.SetColor(&count_color);
        target.DrawText(
            &page_text,
            left_format,
            &page_box,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );

        for button in [&pager.previous, &pager.next] {
            let is_hover = button.enabled && hovered == Some(button.hit);
            let box_rect = rect(
                button.left as f32,
                button.top as f32,
                (button.left + button.width) as f32,
                (button.top + button.height) as f32,
            );
            let rounded = D2D1_ROUNDED_RECT {
                rect: box_rect,
                radiusX: 11.0,
                radiusY: 11.0,
            };
            let fill = if high_contrast {
                if is_hover {
                    colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0)
                } else {
                    colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0)
                }
            } else if !button.enabled {
                ts.pager_disabled_fill
            } else if is_hover {
                ts.hover
            } else {
                ts.pager_fill
            };
            let border = if high_contrast {
                colorref_to_d2d(
                    COLORREF(GetSysColor(if button.enabled {
                        COLOR_WINDOWTEXT
                    } else {
                        COLOR_GRAYTEXT
                    })),
                    1.0,
                )
            } else if !button.enabled {
                ts.pager_disabled_border
            } else if is_hover {
                ts.rim_hover
            } else {
                ts.pager_border
            };
            let text_color = if high_contrast {
                if is_hover {
                    colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0)
                } else {
                    colorref_to_d2d(
                        COLORREF(GetSysColor(if button.enabled {
                            COLOR_WINDOWTEXT
                        } else {
                            COLOR_GRAYTEXT
                        })),
                        1.0,
                    )
                }
            } else if !button.enabled {
                ts.disabled_ink
            } else if is_hover {
                ts.active_ink
            } else {
                ts.ink
            };
            brush.SetColor(&fill);
            target.FillRoundedRectangle(&rounded, brush);
            brush.SetColor(&border);
            target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(
                        box_rect.left + 0.5,
                        box_rect.top + 0.5,
                        box_rect.right - 0.5,
                        box_rect.bottom - 0.5,
                    ),
                    radiusX: 10.5,
                    radiusY: 10.5,
                },
                brush,
                1.0,
                None,
            );
            let label_rect = rect(
                box_rect.left + 8.0,
                box_rect.top,
                (box_rect.right - 8.0).max(box_rect.left + 8.0),
                box_rect.bottom,
            );
            crate::i18n::with_wide(button.label_key, |label| {
                if !high_contrast && !is_hover && ts.text_shadow.a > 0.0 {
                    brush.SetColor(&ts.text_shadow);
                    target.DrawText(
                        label,
                        center_format,
                        &rect(
                            label_rect.left,
                            label_rect.top + 1.0,
                            label_rect.right,
                            label_rect.bottom + 1.0,
                        ),
                        brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                brush.SetColor(&text_color);
                target.DrawText(
                    label,
                    center_format,
                    &label_rect,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            });
        }
    }
}

struct WheelPalette {
    base_wedge: D2D1_COLOR_F,
    hover_wedge: D2D1_COLOR_F,
    confirmed_wedge: D2D1_COLOR_F,
    empty_wedge: D2D1_COLOR_F,
    rim: D2D1_COLOR_F,
    rim_hover: D2D1_COLOR_F,
    arc_hover: D2D1_COLOR_F,
    arc_confirmed: D2D1_COLOR_F,
    hub_fill: D2D1_COLOR_F,
    hub_fill_hover: D2D1_COLOR_F,
    hub_rim: D2D1_COLOR_F,
    hub_rim_hover: D2D1_COLOR_F,
}

impl WheelPalette {
    fn resolve(
        ts: &ThemeSurface,
        high_contrast: bool,
        hc_window: D2D1_COLOR_F,
        hc_highlight: D2D1_COLOR_F,
        hc_highlight_text: D2D1_COLOR_F,
        ink_enabled: D2D1_COLOR_F,
    ) -> Self {
        if high_contrast {
            return Self {
                base_wedge: hc_window,
                hover_wedge: hc_highlight,
                confirmed_wedge: hc_highlight,
                empty_wedge: hc_window,
                rim: ink_enabled,
                rim_hover: hc_highlight_text,
                arc_hover: hc_highlight_text,
                arc_confirmed: hc_highlight_text,
                hub_fill: hc_window,
                hub_fill_hover: hc_highlight,
                hub_rim: ink_enabled,
                hub_rim_hover: hc_highlight_text,
            };
        }
        Self {
            base_wedge: ts.surface,
            hover_wedge: ts.hover,
            confirmed_wedge: ts.confirmed,
            empty_wedge: ts.empty_wedge,
            rim: ts.rim,
            rim_hover: ts.rim_hover,
            arc_hover: ts.arc_hover,
            arc_confirmed: ts.arc_confirmed,
            hub_fill: ts.hub,
            hub_fill_hover: ts.hub_hover,
            hub_rim: ts.hub_rim,
            hub_rim_hover: ts.hub_rim_hover,
        }
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_subwheel(
    target: &ID2D1RenderTarget,
    factory: &ID2D1Factory1,
    wheel_cache: Option<&WheelGeometryCache>,
    brush: &ID2D1SolidColorBrush,
    stroke_round: &ID2D1StrokeStyle,
    slot_format: &IDWriteTextFormat,
    hub_format: &IDWriteTextFormat,
    sub_format: &IDWriteTextFormat,
    toolbar: &Surface,
    logical_w: f32,
    logical_h: f32,
    ts: &ThemeSurface,
    high_contrast: bool,
) {
    let slots = toolbar.subwheel_slots();
    if slots.is_empty() {
        return;
    }
    let hovered_hit = toolbar.panel.as_ref().and_then(|panel| panel.hover);
    let center = Vector2 {
        X: logical_w * 0.5,
        Y: logical_h * 0.5,
    };
    let outer_r = (logical_w.min(logical_h) * 0.5).max(1.0);
    let inner_r = (outer_r * 0.33).round();
    let count = slots.len();
    let gap = 4.5_f32;
    let wedge_outer = (outer_r - 1.5).max(inner_r + 4.0);
    let wedge_inner = inner_r + 2.0;
    let label_r = inner_r + (outer_r - inner_r) * 0.54;
    let (chord, box_h) = subwheel_label_box(inner_r, outer_r, count);
    let (hc_window, hc_highlight, hc_highlight_text, ink_enabled, ink_disabled) = if high_contrast {
        // SAFETY: Reads standard Windows High Contrast system colors only when HC is active.
        unsafe {
            (
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0),
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0),
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0),
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0),
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_GRAYTEXT)), 1.0),
            )
        }
    } else {
        (
            D2D1_COLOR_F::default(),
            D2D1_COLOR_F::default(),
            D2D1_COLOR_F::default(),
            ts.ink,
            ts.disabled_ink,
        )
    };
    let ink_info = if high_contrast {
        ink_enabled
    } else {
        ts.info_ink
    };
    // SAFETY: Called only inside BeginDraw..EndDraw on a live Direct2D render target.
    unsafe {
        let wp = WheelPalette::resolve(
            ts,
            high_contrast,
            hc_window,
            hc_highlight,
            hc_highlight_text,
            ink_enabled,
        );
        for (index, slot) in slots.iter().enumerate() {
            let hovered = slot.enabled && hovered_hit == Some(slot.hit);
            let is_empty = slot.label.is_empty();
            let is_pager = matches!(slot.hit, super::PanelHit::Previous | super::PanelHit::Next);
            let cached_wedge = wheel_cache.and_then(|cache| cache.wedges.get(index));
            let fallback_wedge = if cached_wedge.is_none() {
                create_wedge(factory, center, wedge_inner, wedge_outer, index, count, gap).ok()
            } else {
                None
            };
            if let Some(wedge) = cached_wedge.or(fallback_wedge.as_ref()) {
                let fill = if hovered {
                    wp.hover_wedge
                } else if is_empty || (is_pager && !slot.enabled) {
                    wp.empty_wedge
                } else {
                    wp.base_wedge
                };
                let rim = if hovered { wp.rim_hover } else { wp.rim };
                brush.SetColor(&fill);
                target.FillGeometry(wedge, brush, None);
                brush.SetColor(&rim);
                target.DrawGeometry(wedge, brush, 1.0, None);
            }
            if hovered {
                let cached_arc = wheel_cache.and_then(|cache| cache.arcs.get(index));
                let fallback_arc = if cached_arc.is_none() {
                    create_outer_arc(factory, center, wedge_outer - 1.2, index, count, gap).ok()
                } else {
                    None
                };
                if let Some(arc) = cached_arc.or(fallback_arc.as_ref()) {
                    brush.SetColor(&wp.arc_hover);
                    target.DrawGeometry(arc, brush, 2.8, Some(stroke_round));
                }
            }
            if !is_empty {
                let angle = std::f64::consts::TAU * index as f64 / count as f64;
                let (sin, cos) = angle.sin_cos();
                let x = center.X + sin as f32 * label_r;
                let y = center.Y - cos as f32 * label_r;
                let text_color = if high_contrast && hovered {
                    hc_highlight_text
                } else if slot.enabled {
                    ink_enabled
                } else if is_pager {
                    ink_disabled
                } else {
                    ink_info
                };
                let text_box = rect(
                    x - chord * 0.5,
                    y - box_h * 0.5,
                    x + chord * 0.5,
                    y + box_h * 0.5,
                );
                let draw_sub_shadow = !high_contrast && !hovered && ts.text_shadow.a > 0.0;
                match &slot.label {
                    SlotLabel::Slice(wide) => {
                        if draw_sub_shadow {
                            brush.SetColor(&ts.text_shadow);
                            target.DrawText(
                                wide,
                                slot_format,
                                &rect(
                                    text_box.left,
                                    text_box.top + 1.0,
                                    text_box.right,
                                    text_box.bottom + 1.0,
                                ),
                                brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                DWRITE_MEASURING_MODE_NATURAL,
                            );
                        }
                        brush.SetColor(&text_color);
                        target.DrawText(
                            wide,
                            slot_format,
                            &text_box,
                            brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                    SlotLabel::Key(key) => {
                        crate::i18n::with_wide(key, |wide| {
                            if draw_sub_shadow {
                                brush.SetColor(&ts.text_shadow);
                                target.DrawText(
                                    wide,
                                    slot_format,
                                    &rect(
                                        text_box.left,
                                        text_box.top + 1.0,
                                        text_box.right,
                                        text_box.bottom + 1.0,
                                    ),
                                    brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            }
                            brush.SetColor(&text_color);
                            target.DrawText(
                                wide,
                                slot_format,
                                &text_box,
                                brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                DWRITE_MEASURING_MODE_NATURAL,
                            );
                        });
                    }
                    SlotLabel::Empty => {}
                }
            }
        }
        // Center hub = clickable Back button (‹ Geri / ‹ Back) with optional page count below.
        let hub_r = (inner_r - 2.5).max(8.0);
        let back_hovered = hovered_hit == Some(super::PanelHit::Back);
        let hub = D2D1_ELLIPSE {
            point: center,
            radiusX: hub_r,
            radiusY: hub_r,
        };
        let hub_fill = if back_hovered {
            wp.hub_fill_hover
        } else {
            wp.hub_fill
        };
        let hub_rim = if back_hovered {
            wp.hub_rim_hover
        } else {
            wp.hub_rim
        };
        brush.SetColor(&hub_fill);
        target.FillEllipse(&hub, brush);
        brush.SetColor(&hub_rim);
        target.DrawEllipse(&hub, brush, if back_hovered { 1.6 } else { 1.0 }, None);

        let back_color = if high_contrast && back_hovered {
            hc_highlight_text
        } else {
            ink_enabled
        };
        let draw_hub_shadow = !high_contrast && !back_hovered && ts.text_shadow.a > 0.0;
        if let Some(page_text) = toolbar.subwheel_page_text() {
            let back_box = rect(
                center.X - hub_r + 5.0,
                center.Y - hub_r + 6.0,
                center.X + hub_r - 5.0,
                center.Y + 4.0,
            );
            crate::i18n::with_wide("panel-back", |back_label| {
                if draw_hub_shadow {
                    brush.SetColor(&ts.text_shadow);
                    target.DrawText(
                        back_label,
                        hub_format,
                        &rect(
                            back_box.left,
                            back_box.top + 1.0,
                            back_box.right,
                            back_box.bottom + 1.0,
                        ),
                        brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                brush.SetColor(&back_color);
                target.DrawText(
                    back_label,
                    hub_format,
                    &back_box,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            });
            let page_wide: Vec<u16> = page_text.encode_utf16().collect();
            let page_box = rect(
                center.X - hub_r + 6.0,
                center.Y + 4.0,
                center.X + hub_r - 6.0,
                center.Y + hub_r - 6.0,
            );
            if draw_hub_shadow {
                brush.SetColor(&ts.text_shadow);
                target.DrawText(
                    &page_wide,
                    sub_format,
                    &rect(
                        page_box.left,
                        page_box.top + 1.0,
                        page_box.right,
                        page_box.bottom + 1.0,
                    ),
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            brush.SetColor(&if high_contrast && back_hovered {
                back_color
            } else {
                ink_info
            });
            target.DrawText(
                &page_wide,
                sub_format,
                &page_box,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        } else {
            let back_box = rect(
                center.X - hub_r + 5.0,
                center.Y - hub_r + 4.0,
                center.X + hub_r - 5.0,
                center.Y + hub_r - 4.0,
            );
            crate::i18n::with_wide("panel-back", |back_label| {
                if draw_hub_shadow {
                    brush.SetColor(&ts.text_shadow);
                    target.DrawText(
                        back_label,
                        hub_format,
                        &rect(
                            back_box.left,
                            back_box.top + 1.0,
                            back_box.right,
                            back_box.bottom + 1.0,
                        ),
                        brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                brush.SetColor(&back_color);
                target.DrawText(
                    back_label,
                    hub_format,
                    &back_box,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            });
        }
    }
}

const fn rgba(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

const fn rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbar::encode_panel_items;
    use windows::Win32::UI::WindowsAndMessaging::*;

    fn relative_luminance(c: D2D1_COLOR_F) -> f64 {
        let lin = |v: f32| {
            let v = f64::from(v.clamp(0.0, 1.0));
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn blend_over(fg: D2D1_COLOR_F, bg: D2D1_COLOR_F) -> D2D1_COLOR_F {
        let a = fg.a;
        rgba(
            fg.r * a + bg.r * (1.0 - a),
            fg.g * a + bg.g * (1.0 - a),
            fg.b * a + bg.b * (1.0 - a),
            1.0,
        )
    }

    fn contrast_ratio(a: D2D1_COLOR_F, b: D2D1_COLOR_F) -> f64 {
        let (l1, l2) = (relative_luminance(a), relative_luminance(b));
        let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn all_themes_preserve_wcag_aa_contrast_over_pure_white_and_pure_black() {
        let dark_desktop = rgba(0.0, 0.0, 0.0, 1.0);
        let light_desktop = rgba(1.0, 1.0, 1.0, 1.0);
        for preset in crate::menu::ALL_THEMES {
            for use_backdrop in [false, true] {
                let ts = crate::ui_common::resolve_theme_surface_for_preset(
                    preset,
                    None,
                    use_backdrop,
                    use_backdrop,
                    None,
                );
                for desktop in [dark_desktop, light_desktop] {
                    let base = blend_over(ts.surface, desktop);
                    let hub = blend_over(ts.hub, desktop);
                    let hover = blend_over(ts.hover, desktop);
                    let confirmed = blend_over(ts.confirmed, desktop);
                    // Hover and confirmed pills always maintain WCAG AA (>= 4.5:1) even on clear glass.
                    assert!(
                        contrast_ratio(ts.active_ink, hover) >= 4.5,
                        "hover contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                        contrast_ratio(ts.active_ink, hover)
                    );
                    assert!(
                        contrast_ratio(ts.confirmed_ink, confirmed) >= 4.5,
                        "confirmed contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                        contrast_ratio(ts.confirmed_ink, confirmed)
                    );
                    // Opaque themes and >= 65% frosted themes maintain >= 4.5:1 even against pure
                    // white/black; ultra-clear glass (e.g. default 20% Glass) intentionally shows
                    // the blurred backdrop and guarantees active text drop-shadow + bright rim.
                    let ultra_clear = ts.glass_active && ts.surface.a < 0.65;
                    if ultra_clear {
                        if preset == crate::menu::ThemePreset::SmokedGlass {
                            assert!(
                                ts.text_shadow.a >= 0.45 && ts.rim.a >= 0.07 && ts.sheen.a == 0.0,
                                "Smoked Glass must keep legibility shadow, calm rim, and zero sheen"
                            );
                        } else {
                            assert!(
                                ts.text_shadow.a >= 0.45 && ts.rim.a >= 0.24,
                                "ultra-clear glass must enable legibility shadow and crisp rim for {preset:?}"
                            );
                        }
                        if desktop.r < 0.5 {
                            assert!(
                                contrast_ratio(ts.ink, base) >= 10.0,
                                "dark-backdrop contrast failed for {preset:?}: {:.2}",
                                contrast_ratio(ts.ink, base)
                            );
                        }
                    } else {
                        assert!(
                            contrast_ratio(ts.ink, base) >= 4.5,
                            "base contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                            contrast_ratio(ts.ink, base)
                        );
                        assert!(
                            contrast_ratio(ts.ink, hub) >= 4.5,
                            "hub contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                            contrast_ratio(ts.ink, hub)
                        );
                        let info_fg = blend_over(ts.info_ink, base);
                        assert!(
                            contrast_ratio(info_fg, base) >= 4.5,
                            "info/pager-count contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                            contrast_ratio(info_fg, base)
                        );
                    }
                    let pager_idle = blend_over(ts.pager_fill, base);
                    assert!(
                        contrast_ratio(ts.ink, pager_idle) >= 4.5,
                        "pager idle contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                        contrast_ratio(ts.ink, pager_idle)
                    );
                    if !ultra_clear || desktop.r < 0.5 {
                        let emblem_fg = blend_over(ts.emblem_ink, hub);
                        assert!(
                            contrast_ratio(emblem_fg, hub) >= 2.2,
                            "hub idle emblem contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                            contrast_ratio(emblem_fg, hub)
                        );
                    }
                }
                if !ts.glass_active {
                    assert!(
                        (relative_luminance(ts.pager_fill) - relative_luminance(ts.surface)).abs()
                            > 0.004,
                        "enabled pager fill collapsed into surface for {preset:?}"
                    );
                    assert_eq!(ts.pager_disabled_fill.a, 0.0);
                }
                if preset.is_light() {
                    let arc = blend_over(ts.arc_confirmed, light_desktop);
                    assert!(
                        contrast_ratio(arc, light_desktop) >= 4.5,
                        "light arc_confirmed contrast failed for {preset:?}: {:.2}",
                        contrast_ratio(arc, light_desktop)
                    );
                }
            }
        }
    }

    #[test]
    fn glass_themes_and_opacity_control_produce_distinct_surfaces() {
        let clear = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Glass,
            None,
            true,
            true,
            None,
        );
        let light_glass = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::LightGlass,
            None,
            true,
            true,
            None,
        );
        let ocean = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Ocean,
            None,
            true,
            true,
            None,
        );
        let forest = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Forest,
            None,
            true,
            true,
            None,
        );
        let sunset = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Sunset,
            None,
            true,
            true,
            None,
        );
        let amoled = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Amoled,
            None,
            true,
            true,
            None,
        );
        // Glass defaults to balanced 40% neutral smoke glass, distinctly clearer than 72% tinted glass and 100% AMOLED.
        assert!(clear.glass_active && (clear.surface.a - 0.40).abs() < 0.01);
        assert!(clear.text_shadow.a >= 0.55);
        assert!(light_glass.glass_active && light_glass.is_light);
        assert!(
            ocean.surface.b > ocean.surface.r
                && forest.surface.g > forest.surface.r
                && sunset.surface.r > sunset.surface.b
        );
        assert!(!amoled.glass_active && amoled.surface.a == 1.0 && amoled.surface.r == 0.0);
        // Custom opacity smoothly scales Glass from 20% to 100% solid.
        let low = backdrop_tint(crate::menu::ThemePreset::Glass, Some(25), false);
        let mid = backdrop_tint(crate::menu::ThemePreset::Glass, Some(60), false);
        let solid = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Glass,
            Some(100),
            true,
            true,
            None,
        );
        assert!(low.A < mid.A);
        assert!(!solid.glass_active && solid.surface.a == 1.0);
        // Even a solid theme turns into blurred glass when user lowers opacity below 100%.
        let translucent_amoled = crate::ui_common::resolve_theme_surface_for_preset(
            crate::menu::ThemePreset::Amoled,
            Some(60),
            true,
            true,
            None,
        );
        assert!(
            translucent_amoled.glass_active && (translucent_amoled.surface.a - 0.60).abs() < 0.01
        );
    }

    #[test]
    fn radial_wheel_and_subwheel_label_boxes_fit_inside_inner_wedge_chord() {
        for count in 2..=8 {
            let angle = std::f32::consts::PI / count as f32;
            for content in [0_usize, 2] {
                let (inner_r, outer_r) = super::super::wheel_radii_for_content(count, content);
                let label_r = inner_r + (outer_r - inner_r) * 0.54;
                let inner_text_r =
                    (label_r - if content == 0 { 22.0 } else { 7.0 }).max(inner_r + 4.0);
                let avail_chord = 2.0 * inner_text_r * angle.sin() - 4.5;
                let w = main_wheel_label_width(inner_r, outer_r, count, content);
                assert!(
                    w <= avail_chord,
                    "main wheel label box {w:.1} exceeded inner chord {avail_chord:.1} for count={count} content={content}"
                );
            }
            let (inner_r, outer_r) = super::super::wheel_radii_for(count);
            let label_r = inner_r + (outer_r - inner_r) * 0.54;
            let (chord, box_h) = subwheel_label_box(inner_r, outer_r, count);
            let inner_text_r = (label_r - box_h * 0.5).max(inner_r + 4.0);
            let avail_chord = 2.0 * inner_text_r * angle.sin() - 4.5;
            assert!(
                chord <= avail_chord,
                "subwheel label box {chord:.1} exceeded inner chord {avail_chord:.1} for count={count}"
            );
        }
    }

    #[test]
    fn custom_accent_colors_meet_wcag_aa_contrast_across_all_themes_and_backdrops() {
        let dark_desktop = rgba(0.0, 0.0, 0.0, 1.0);
        let light_desktop = rgba(1.0, 1.0, 1.0, 1.0);
        let accents = [
            (0x00, 0x78, 0xD4),
            (0x00, 0x99, 0xBC),
            (0x00, 0xB2, 0x94),
            (0x10, 0x89, 0x3E),
            (0x87, 0x64, 0xB8),
            (0xE3, 0x00, 0x8C),
            (0xE8, 0x11, 0x23),
            (0xF7, 0x63, 0x0C),
            (0xFF, 0xB9, 0x00),
            (0xE5, 0xE7, 0xEB),
            (0, 0, 0),
            (255, 255, 255),
            (255, 255, 0),
            (0, 255, 0),
            (255, 0, 255),
        ];
        for rgb in accents {
            for preset in crate::menu::ALL_THEMES {
                for use_backdrop in [false, true] {
                    let ts = crate::ui_common::resolve_theme_surface_for_preset(
                        preset,
                        None,
                        use_backdrop,
                        use_backdrop,
                        Some(rgb),
                    );
                    for desktop in [dark_desktop, light_desktop] {
                        let hover = blend_over(ts.hover, desktop);
                        assert!(
                            contrast_ratio(ts.active_ink, hover) >= 4.5,
                            "custom accent {rgb:?} hover contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                            contrast_ratio(ts.active_ink, hover)
                        );
                        let hub_hover = blend_over(ts.hub_hover, desktop);
                        assert!(
                            contrast_ratio(ts.active_ink, hub_hover) >= 4.5,
                            "custom accent {rgb:?} hub_hover contrast failed for {preset:?} backdrop={use_backdrop}: {:.2}",
                            contrast_ratio(ts.active_ink, hub_hover)
                        );
                    }
                }
            }
        }
        assert!(should_draw_hub_emblem(4, true));
        assert!(should_draw_hub_emblem(4, false));
        assert!(!should_draw_hub_emblem(0, true));
        assert!(!should_draw_hub_emblem(1, true));
        assert!(should_draw_hub_emblem(0, false));
    }

    #[test]
    #[ignore = "requires a Windows desktop and a Direct3D device"]
    fn host_backdrop_accepts_a_rendered_toolbar_surface() -> Result<()> {
        // SAFETY: This test owns the hidden HWND and destroys it after releasing Composition.
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
                w!("STATIC"),
                w!("Vellium Text Actions renderer test"),
                WS_POPUP,
                0,
                0,
                320,
                64,
                None,
                None,
                None,
                None,
            )?;
            let result = (|| {
                let mut surface = Glass::new(hwnd)?;
                let mut toolbar = Surface::new();
                toolbar.transparent = transparency_enabled();
                toolbar.actions = vec![Action::Cut, Action::Copy, Action::Paste, Action::Delete];
                toolbar.enabled = vec![Action::Copy];
                let first = surface.draw(&toolbar, 320, 64);
                toolbar.panel = Some(super::super::Panel {
                    kind: 4,
                    items: encode_panel_items(vec![(2, "Düz metin olarak kopyala".into())]),
                    page: 0,
                    page_size: 7,
                    hover: None,
                    pressed: None,
                    original: RECT::default(),
                    original_dpi: 96,
                    toolbar_x: 0,
                    toolbar_y: 0,
                    list_x: 0,
                    list_y: 64,
                    list_width: 320,
                    width: 320,
                    radial_subwheel: false,
                    side_attached: false,
                });
                let second = surface.draw(&toolbar, 320, 110);
                toolbar.layout = crate::menu::ToolbarLayout::VerticalList;
                toolbar.panel = None;
                let vlist = surface.draw(&toolbar, 160, 148);
                toolbar.panel = Some(super::super::Panel {
                    kind: 4,
                    items: encode_panel_items(vec![(2, "Düz metin olarak kopyala".into())]),
                    page: 0,
                    page_size: 7,
                    hover: None,
                    pressed: None,
                    original: RECT::default(),
                    original_dpi: 96,
                    toolbar_x: 0,
                    toolbar_y: 0,
                    list_x: 160,
                    list_y: 0,
                    list_width: 296,
                    width: 456,
                    radial_subwheel: false,
                    side_attached: true,
                });
                let vlist_side = surface.draw(&toolbar, 456, 148);
                toolbar.layout = crate::menu::ToolbarLayout::VerticalStack;
                toolbar.panel = None;
                let vstack = surface.draw(&toolbar, 88, 236);
                toolbar.layout = crate::menu::ToolbarLayout::Radial;
                let small_wheel = surface.draw(&toolbar, 183, 183);
                let large_wheel = surface.draw(&toolbar, 239, 239);
                toolbar.high_contrast = true;
                let high_contrast_wheel = surface.draw(&toolbar, 239, 239);
                toolbar.high_contrast = false;
                toolbar.panel = Some(super::super::Panel {
                    kind: 4,
                    items: encode_panel_items(vec![(2, "Düz metin olarak kopyala".into())]),
                    page: 0,
                    page_size: 7,
                    hover: None,
                    pressed: None,
                    original: RECT::default(),
                    original_dpi: 96,
                    toolbar_x: 0,
                    toolbar_y: 0,
                    list_x: 0,
                    list_y: 0,
                    list_width: 260,
                    width: 260,
                    radial_subwheel: true,
                    side_attached: false,
                });
                let subwheel = surface.draw(&toolbar, 260, 260);
                surface.detach();
                first
                    .and(second)
                    .and(vlist)
                    .and(vlist_side)
                    .and(vstack)
                    .and(small_wheel)
                    .and(large_wheel)
                    .and(high_contrast_wheel)
                    .and(subwheel)
            })();
            let _ = DestroyWindow(hwnd);
            result
        }
    }
}
