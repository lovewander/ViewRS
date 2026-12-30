//! 轻量图片编辑（裁剪、旋转、翻转、调色、快速保存）弹窗与交互。

use std::borrow::Cow;
use std::sync::Arc;

use arboard::{Clipboard, ImageData};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, ScrollDelta, ScrollEvent, StatefulInteractiveElement, Styled,
    Window, div, img, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::{CropDragMode, ThemeMode, ThemePalette};
use super::widgets::{editor_stepper_row, option_chip};
use crate::decoder::Rotation;
use crate::editor::{self, CropAspect, CropRect, EditAdjustments, ExportFormat, ExportSettings};
use crate::i18n::Locale;

/// 编辑器预览图最长边上限（提高至 2048px，支持放大 4×–8× 精准裁剪时仍保持清晰）。
const EDITOR_PREVIEW_MAX_EDGE: u32 = 2048;
/// 裁剪预览区缩放倍率范围（1.0 = 完整适应预览框，最高 8.0×）。
const EDITOR_MIN_ZOOM: f32 = 1.0;
const EDITOR_MAX_ZOOM: f32 = 8.0;

fn clamp_editor_pan(
    pan_x: f32,
    pan_y: f32,
    draw_w: f32,
    draw_h: f32,
    box_w: f32,
    box_h: f32,
) -> (f32, f32) {
    let max_x = ((draw_w - box_w) * 0.5).max(0.0);
    let max_y = ((draw_h - box_h) * 0.5).max(0.0);
    (pan_x.clamp(-max_x, max_x), pan_y.clamp(-max_y, max_y))
}

#[allow(clippy::too_many_arguments)]
fn zoom_editor_at(
    old_zoom: f32,
    pan_x: f32,
    pan_y: f32,
    target_zoom: f32,
    cursor_x: f32,
    cursor_y: f32,
    box_left: f32,
    box_top: f32,
    box_w: f32,
    box_h: f32,
    base_w: f32,
    base_h: f32,
) -> (f32, f32, f32) {
    let old_z = old_zoom.clamp(EDITOR_MIN_ZOOM, EDITOR_MAX_ZOOM);
    let new_z = target_zoom.clamp(EDITOR_MIN_ZOOM, EDITOR_MAX_ZOOM);
    if (new_z - EDITOR_MIN_ZOOM).abs() < 1e-4 {
        return (EDITOR_MIN_ZOOM, 0.0, 0.0);
    }
    let ratio = new_z / old_z;
    let cx = cursor_x - (box_left + box_w * 0.5);
    let cy = cursor_y - (box_top + box_h * 0.5);
    let next_pan_x = cx - (cx - pan_x) * ratio;
    let next_pan_y = cy - (cy - pan_y) * ratio;
    let (clamped_x, clamped_y) = clamp_editor_pan(
        next_pan_x,
        next_pan_y,
        base_w * new_z,
        base_h * new_z,
        box_w,
        box_h,
    );
    (new_z, clamped_x, clamped_y)
}

impl ViewRsApp {
    pub(super) fn open_editor_dialog(&mut self, cx: &mut Context<Self>) {
        self.mark_active();
        let Some(image) = self.load_current_full_image() else {
            let locale = self.locale();
            self.show_toast(
                locale.pick(
                    "暂无可编辑的图片",
                    "暫無可編輯的圖片",
                    "No image to edit",
                    "編集できる画像がありません",
                ),
                true,
                cx,
            );
            return;
        };
        let base_rgba = Arc::new(image.to_rgba_image());
        self.editor_edits = EditAdjustments::default();
        self.editor_preview = Some(editor::build_editor_preview(
            &base_rgba,
            &self.editor_edits,
            EDITOR_PREVIEW_MAX_EDGE,
        ));
        self.editor_base_rgba = Some(base_rgba);
        self.editor_crop_drag = None;
        self.editor_zoom = EDITOR_MIN_ZOOM;
        self.editor_pan_x = 0.0;
        self.editor_pan_y = 0.0;
        self.editor_saving = false;
        self.show_editor_dialog = true;
        cx.notify();
    }

    pub(super) fn close_editor_dialog(&mut self, cx: &mut Context<Self>) {
        if self.editor_saving {
            return;
        }
        self.show_editor_dialog = false;
        self.editor_crop_drag = None;
        self.editor_zoom = EDITOR_MIN_ZOOM;
        self.editor_pan_x = 0.0;
        self.editor_pan_y = 0.0;
        if let Some(old) = self.editor_preview.take() {
            cx.drop_image(old, None);
        }
        self.editor_base_rgba = None;
        cx.notify();
    }

    fn refresh_editor_preview(&mut self, cx: &mut Context<Self>) {
        if let Some(ref base) = self.editor_base_rgba {
            let next =
                editor::build_editor_preview(base, &self.editor_edits, EDITOR_PREVIEW_MAX_EDGE);
            if let Some(old) = self.editor_preview.replace(next) {
                cx.drop_image(old, None);
            }
            cx.notify();
        }
    }

    fn editor_rotate_90(&mut self, dir: Rotation, cx: &mut Context<Self>) {
        let Some(base) = self.editor_base_rgba.as_ref() else {
            return;
        };
        let rotated = match dir {
            Rotation::Cw90 => image::imageops::rotate90(base.as_ref()),
            Rotation::Ccw90 => image::imageops::rotate270(base.as_ref()),
        };
        self.editor_edits.crop = CropRect::full();
        self.editor_edits.crop_aspect = CropAspect::Free;
        self.editor_zoom = EDITOR_MIN_ZOOM;
        self.editor_pan_x = 0.0;
        self.editor_pan_y = 0.0;
        self.editor_base_rgba = Some(Arc::new(rotated));
        self.refresh_editor_preview(cx);
    }

    fn copy_edited_to_clipboard(&mut self, cx: &mut Context<Self>) {
        let Some(base) = self.editor_base_rgba.as_ref() else {
            return;
        };
        let edited = editor::apply_edits(base, &self.editor_edits, true);
        let img_data = ImageData {
            width: edited.width() as usize,
            height: edited.height() as usize,
            bytes: Cow::Borrowed(edited.as_raw()),
        };
        let locale = self.locale();
        match Clipboard::new().and_then(|mut cb| cb.set_image(img_data)) {
            Ok(()) => {
                self.show_editor_dialog = false;
                self.editor_crop_drag = None;
                if let Some(old) = self.editor_preview.take() {
                    cx.drop_image(old, None);
                }
                self.editor_base_rgba = None;
                self.show_toast(
                    locale.pick(
                        "已复制图片",
                        "已複製圖片",
                        "Image copied",
                        "画像をコピーしました",
                    ),
                    false,
                    cx,
                );
                cx.notify();
            }
            Err(err) => {
                let msg = match locale {
                    Locale::ZhCn => format!("剪贴板暂不可用：{err}"),
                    Locale::ZhTw => format!("剪貼簿暫不可用：{err}"),
                    Locale::EnUs => format!("Clipboard unavailable: {err}"),
                    Locale::JaJp => format!("クリップボードを利用できません：{err}"),
                };
                self.show_toast(msg, true, cx);
            }
        }
    }

    fn quick_save_edited_png(&mut self, cx: &mut Context<Self>) {
        if self.editor_saving {
            return;
        }
        let Some(path) = self.files.get(self.current_index).cloned() else {
            return;
        };
        let Some(base) = self.editor_base_rgba.clone() else {
            return;
        };
        let edits = self.editor_edits;
        let overwrite_pref = self.settings.editor_overwrite_original;
        self.editor_saving = true;
        cx.notify();
        let src_path = path.clone();
        let task = cx.background_executor().spawn(async move {
            let edited = editor::apply_edits(&base, &edits, true);
            let native_fmt = ExportFormat::from_source_path(&src_path);
            let settings = ExportSettings {
                format: native_fmt.unwrap_or(ExportFormat::Png),
                ..ExportSettings::default()
            };
            let did_overwrite = overwrite_pref && native_fmt.is_some();
            let dest = if did_overwrite {
                src_path.clone()
            } else {
                editor::unique_export_path(&src_path, &settings, true)
            };
            editor::encode_image_to_path(&edited, &dest, &settings).map(|()| (dest, did_overwrite))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |app, cx| {
                app.editor_saving = false;
                match result {
                    Ok((dest, did_overwrite)) => {
                        let locale = app.locale();
                        let name = dest
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or_else(|| locale.pick("图片", "圖片", "image", "画像"))
                            .to_owned();
                        app.show_editor_dialog = false;
                        app.editor_crop_drag = None;
                        if let Some(old) = app.editor_preview.take() {
                            cx.drop_image(old, None);
                        }
                        app.editor_base_rgba = None;
                        if did_overwrite {
                            app.cache.invalidate_path(&path);
                            app.thumbs.invalidate_path(&path);
                            app.rotation_turns = 0;
                            app.load_current_image(true, None, cx);
                            if app.show_filmstrip && app.files.len() >= 2 {
                                app.thumb_loader.schedule(&app.files, app.current_index);
                            }
                            let msg = match locale {
                                Locale::ZhCn => format!("已覆盖保存：{name}"),
                                Locale::ZhTw => format!("已覆蓋儲存：{name}"),
                                Locale::EnUs => format!("Saved (overwritten): {name}"),
                                Locale::JaJp => format!("上書き保存しました：{name}"),
                            };
                            app.show_toast(msg, false, cx);
                        } else {
                            let msg = match locale {
                                Locale::ZhCn => format!("已保存：{name}"),
                                Locale::ZhTw => format!("已儲存：{name}"),
                                Locale::EnUs => format!("Saved: {name}"),
                                Locale::JaJp => format!("保存しました：{name}"),
                            };
                            app.show_toast(msg, false, cx);
                        }
                    }
                    Err(err) => {
                        app.show_toast(err, true, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn render_editor_dialog(
        &self,
        palette: ThemePalette,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(ref base) = self.editor_base_rgba else {
            return div().id("editor-empty");
        };
        let Some(ref preview) = self.editor_preview else {
            return div().id("editor-empty-preview");
        };
        let locale = self.locale();
        let img_w = base.width();
        let img_h = base.height();
        let edits = self.editor_edits;
        let primary_fg = match self.theme {
            ThemeMode::Dark => 0x131314,
            ThemeMode::Light => 0xffffff,
        };
        let overlay_bg = match self.theme {
            ThemeMode::Dark => gpui::rgba(0x000000b0),
            ThemeMode::Light => gpui::rgba(0x00000055),
        };
        let stage_bg = match self.theme {
            ThemeMode::Dark => 0x18191b,
            ThemeMode::Light => 0xf0f2f5,
        };
        let mask_bg = gpui::rgba(0x0000008c);

        let vp = window.viewport_size();
        let vw = f32::from(vp.width);
        let vh = f32::from(vp.height);
        let dialog_w = (vw - 48.0).min(1120.0).max(560.0_f32.min(vw));
        let dialog_h = (vh - 48.0).min(700.0).max(460.0_f32.min(vh));
        let left_w = 288.0_f32;
        let right_w = (dialog_w - left_w - 1.0).max(240.0);
        let right_h = (dialog_h - 52.0 - 60.0).max(260.0);
        let stage_box_w = (right_w - 32.0).max(180.0);
        let stage_box_h = (right_h - 60.0).max(180.0);
        let fit_scale = (stage_box_w / img_w.max(1) as f32).min(stage_box_h / img_h.max(1) as f32);
        let base_w = (img_w.max(1) as f32 * fit_scale).max(16.0);
        let base_h = (img_h.max(1) as f32 * fit_scale).max(16.0);
        let zoom = self.editor_zoom.clamp(EDITOR_MIN_ZOOM, EDITOR_MAX_ZOOM);
        let draw_w = base_w * zoom;
        let draw_h = base_h * zoom;
        let (pan_x, pan_y) = clamp_editor_pan(
            self.editor_pan_x,
            self.editor_pan_y,
            draw_w,
            draw_h,
            stage_box_w,
            stage_box_h,
        );
        let stage_box_left = (vw - dialog_w) * 0.5 + left_w + 1.0 + (right_w - stage_box_w) * 0.5;
        let stage_box_top = (vh - dialog_h) * 0.5 + 52.0 + 16.0;
        let img_rel_x = (stage_box_w - draw_w) * 0.5 + pan_x;
        let img_rel_y = (stage_box_h - draw_h) * 0.5 + pan_y;
        let stage_left = stage_box_left + img_rel_x;
        let stage_top = stage_box_top + img_rel_y;
        let zoom_pct = (zoom * 100.0).round() as u32;

        let crop = edits.crop.clamped();
        let cx_px = crop.x * draw_w;
        let cy_px = crop.y * draw_h;
        let cw_px = crop.w * draw_w;
        let ch_px = crop.h * draw_h;
        let (_, _, out_cw, out_ch) = crop.to_pixel_rect(img_w, img_h);

        let mut aspect_row_1 = div().flex().gap_2();
        for (i, &aspect) in CropAspect::ALL[..3].iter().enumerate() {
            let active = edits.crop_aspect == aspect;
            aspect_row_1 = aspect_row_1.child(option_chip(
                ("ed-asp-a", i),
                aspect.label(locale),
                active,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.editor_edits.crop_aspect = aspect;
                    if let Some(ref b) = this.editor_base_rgba {
                        this.editor_edits.crop =
                            CropRect::centered_for_aspect(aspect, b.width(), b.height());
                    }
                    cx.notify();
                }),
            ));
        }
        let mut aspect_row_2 = div().flex().gap_2();
        for (i, &aspect) in CropAspect::ALL[3..].iter().enumerate() {
            let active = edits.crop_aspect == aspect;
            aspect_row_2 = aspect_row_2.child(option_chip(
                ("ed-asp-b", i),
                aspect.label(locale),
                active,
                palette,
                cx.listener(move |this, _, _, cx| {
                    this.editor_edits.crop_aspect = aspect;
                    if let Some(ref b) = this.editor_base_rgba {
                        this.editor_edits.crop =
                            CropRect::centered_for_aspect(aspect, b.width(), b.height());
                    }
                    cx.notify();
                }),
            ));
        }

        let left = div()
            .id("editor-left-panel")
            .w(px(left_w))
            .flex_shrink_0()
            .overflow_y_scroll()
            .border_r_1()
            .border_color(rgb(palette.border_color))
            .px_5()
            .py_4()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_color(rgb(palette.text_muted)).child(locale.pick(
                                "裁剪",
                                "裁剪",
                                "Crop",
                                "切り抜き",
                            )))
                            .child(
                                div()
                                    .id("ed-reset-crop")
                                    .text_color(rgb(palette.accent))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.editor_edits.crop_aspect = CropAspect::Free;
                                        this.editor_edits.crop = CropRect::full();
                                        cx.notify();
                                    }))
                                    .child(locale.pick(
                                        "重置裁剪",
                                        "重設裁剪",
                                        "Reset Crop",
                                        "切り抜きリセット",
                                    )),
                            ),
                    )
                    .child(aspect_row_1)
                    .child(aspect_row_2),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_color(rgb(palette.text_muted)).child(locale.pick(
                        "旋转与翻转",
                        "旋轉與翻轉",
                        "Rotate & Flip",
                        "回転と反転",
                    )))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(option_chip(
                                "ed-flip-h",
                                locale.pick("水平翻转", "水平翻轉", "Flip H", "左右反転"),
                                edits.flip_h,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.editor_edits.flip_h = !this.editor_edits.flip_h;
                                    this.refresh_editor_preview(cx);
                                }),
                            ))
                            .child(option_chip(
                                "ed-flip-v",
                                locale.pick("垂直翻转", "垂直翻轉", "Flip V", "上下反転"),
                                edits.flip_v,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.editor_edits.flip_v = !this.editor_edits.flip_v;
                                    this.refresh_editor_preview(cx);
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(option_chip(
                                "ed-rot-ccw",
                                locale.pick("左转 90°", "左轉 90°", "Left 90°", "左 90°"),
                                false,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.editor_rotate_90(Rotation::Ccw90, cx);
                                }),
                            ))
                            .child(option_chip(
                                "ed-rot-cw",
                                locale.pick("右转 90°", "右轉 90°", "Right 90°", "右 90°"),
                                false,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.editor_rotate_90(Rotation::Cw90, cx);
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_color(rgb(palette.text_muted))
                            .child(locale.pick("调整", "調整", "Adjust", "調整")),
                    )
                    .child(editor_stepper_row(
                        "ed-bri",
                        locale.pick("亮度", "亮度", "Brightness", "明るさ"),
                        edits.brightness,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.editor_edits.brightness =
                                (this.editor_edits.brightness - 10).max(-100);
                            this.refresh_editor_preview(cx);
                        }),
                        cx.listener(|this, _, _, cx| {
                            this.editor_edits.brightness =
                                (this.editor_edits.brightness + 10).min(100);
                            this.refresh_editor_preview(cx);
                        }),
                    ))
                    .child(editor_stepper_row(
                        "ed-con",
                        locale.pick("对比度", "對比度", "Contrast", "コントラスト"),
                        edits.contrast,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.editor_edits.contrast =
                                (this.editor_edits.contrast - 10).max(-100);
                            this.refresh_editor_preview(cx);
                        }),
                        cx.listener(|this, _, _, cx| {
                            this.editor_edits.contrast = (this.editor_edits.contrast + 10).min(100);
                            this.refresh_editor_preview(cx);
                        }),
                    ))
                    .child(editor_stepper_row(
                        "ed-sat",
                        locale.pick("饱和度", "飽和度", "Saturation", "彩度"),
                        edits.saturation,
                        palette,
                        cx.listener(|this, _, _, cx| {
                            this.editor_edits.saturation =
                                (this.editor_edits.saturation - 10).max(-100);
                            this.refresh_editor_preview(cx);
                        }),
                        cx.listener(|this, _, _, cx| {
                            this.editor_edits.saturation =
                                (this.editor_edits.saturation + 10).min(100);
                            this.refresh_editor_preview(cx);
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(option_chip(
                                "ed-gray",
                                locale.pick("灰度", "灰階", "Grayscale", "グレースケール"),
                                edits.grayscale,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.editor_edits.grayscale = !this.editor_edits.grayscale;
                                    this.refresh_editor_preview(cx);
                                }),
                            ))
                            .child(option_chip(
                                "ed-inv",
                                locale.pick("反色", "反色", "Invert", "色反転"),
                                edits.invert,
                                palette,
                                cx.listener(|this, _, _, cx| {
                                    this.editor_edits.invert = !this.editor_edits.invert;
                                    this.refresh_editor_preview(cx);
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .id("ed-reset-all")
                    .mt_1()
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .text_color(rgb(palette.text_muted))
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.editor_edits.reset_all();
                        this.refresh_editor_preview(cx);
                    }))
                    .child(locale.pick("全部重置", "全部重設", "Reset All", "すべてリセット")),
            );

        let crop_image_layer = div()
            .id("editor-crop-image-layer")
            .absolute()
            .left(px(img_rel_x))
            .top(px(img_rel_y))
            .w(px(draw_w))
            .h(px(draw_h))
            .child(img(Arc::clone(preview)).size_full())
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(cy_px))
                    .bg(mask_bg),
            )
            .child(
                div()
                    .absolute()
                    .top(px(cy_px + ch_px))
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .bg(mask_bg),
            )
            .child(
                div()
                    .absolute()
                    .top(px(cy_px))
                    .left_0()
                    .w(px(cx_px))
                    .h(px(ch_px))
                    .bg(mask_bg),
            )
            .child(
                div()
                    .absolute()
                    .top(px(cy_px))
                    .left(px(cx_px + cw_px))
                    .right_0()
                    .h(px(ch_px))
                    .bg(mask_bg),
            )
            .child(
                div()
                    .absolute()
                    .left(px(cx_px))
                    .top(px(cy_px))
                    .w(px(cw_px))
                    .h(px(ch_px))
                    .border_2()
                    .border_color(rgb(palette.accent)),
            );

        let crop_stage = div()
            .id("editor-crop-stage")
            .relative()
            .w(px(stage_box_w))
            .h(px(stage_box_h))
            .rounded_lg()
            .overflow_hidden()
            .bg(rgb(stage_bg))
            .cursor_crosshair()
            .on_scroll(cx.listener(move |this, ev: &ScrollEvent, _, cx| {
                cx.stop_propagation();
                let dy = match ev.delta {
                    ScrollDelta::Lines(p) => p.y,
                    ScrollDelta::Pixels(p) => f32::from(p.y) / 40.0,
                };
                if dy.abs() < 1e-4 {
                    return;
                }
                let factor = if dy > 0.0 { 1.18 } else { 1.0 / 1.18 };
                let (nz, npx, npy) = zoom_editor_at(
                    this.editor_zoom,
                    this.editor_pan_x,
                    this.editor_pan_y,
                    this.editor_zoom * factor,
                    f32::from(ev.position.x),
                    f32::from(ev.position.y),
                    stage_box_left,
                    stage_box_top,
                    stage_box_w,
                    stage_box_h,
                    base_w,
                    base_h,
                );
                this.editor_zoom = nz;
                this.editor_pan_x = npx;
                this.editor_pan_y = npy;
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let nx = ((f32::from(ev.position.x) - stage_left) / draw_w).clamp(0.0, 1.0);
                    let ny = ((f32::from(ev.position.y) - stage_top) / draw_h).clamp(0.0, 1.0);
                    let cur = this.editor_edits.crop.clamped();
                    let inside = !cur.is_full()
                        && nx >= cur.x
                        && nx <= cur.x + cur.w
                        && ny >= cur.y
                        && ny <= cur.y + cur.h;
                    this.editor_crop_drag = Some(if inside {
                        CropDragMode::Move {
                            start_x: nx,
                            start_y: ny,
                            orig: cur,
                        }
                    } else {
                        CropDragMode::Draw {
                            start_x: nx,
                            start_y: ny,
                        }
                    });
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if this.editor_zoom > EDITOR_MIN_ZOOM + 1e-4 {
                        this.editor_crop_drag = Some(CropDragMode::Pan {
                            start_x: f32::from(ev.position.x),
                            start_y: f32::from(ev.position.y),
                            orig_pan_x: pan_x,
                            orig_pan_y: pan_y,
                        });
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if this.editor_zoom > EDITOR_MIN_ZOOM + 1e-4 {
                        this.editor_crop_drag = Some(CropDragMode::Pan {
                            start_x: f32::from(ev.position.x),
                            start_y: f32::from(ev.position.y),
                            orig_pan_x: pan_x,
                            orig_pan_y: pan_y,
                        });
                    }
                }),
            )
            .on_mouse_move(cx.listener(move |this, ev: &MouseMoveEvent, _, cx| {
                let Some(mode) = this.editor_crop_drag else {
                    return;
                };
                match mode {
                    CropDragMode::Pan {
                        start_x,
                        start_y,
                        orig_pan_x,
                        orig_pan_y,
                    } => {
                        let dx = f32::from(ev.position.x) - start_x;
                        let dy = f32::from(ev.position.y) - start_y;
                        let (npx, npy) = clamp_editor_pan(
                            orig_pan_x + dx,
                            orig_pan_y + dy,
                            draw_w,
                            draw_h,
                            stage_box_w,
                            stage_box_h,
                        );
                        this.editor_pan_x = npx;
                        this.editor_pan_y = npy;
                    }
                    CropDragMode::Move {
                        start_x,
                        start_y,
                        orig,
                    } => {
                        let nx = ((f32::from(ev.position.x) - stage_left) / draw_w).clamp(0.0, 1.0);
                        let ny = ((f32::from(ev.position.y) - stage_top) / draw_h).clamp(0.0, 1.0);
                        this.editor_edits.crop = CropRect {
                            x: orig.x + (nx - start_x),
                            y: orig.y + (ny - start_y),
                            w: orig.w,
                            h: orig.h,
                        }
                        .clamped();
                    }
                    CropDragMode::Draw { start_x, start_y } => {
                        let nx = ((f32::from(ev.position.x) - stage_left) / draw_w).clamp(0.0, 1.0);
                        let ny = ((f32::from(ev.position.y) - stage_top) / draw_h).clamp(0.0, 1.0);
                        let min_span = (0.04 / zoom).max(0.008);
                        let mut dx = (nx - start_x).abs().max(min_span);
                        let mut dy = (ny - start_y).abs().max(min_span);
                        if let Some(target_ratio) = this.editor_edits.crop_aspect.ratio() {
                            let norm_ratio = target_ratio * (draw_h / draw_w);
                            dy = dx / norm_ratio;
                            if start_y + dy > 1.0 && ny >= start_y {
                                dy = (1.0 - start_y).max(min_span);
                                dx = dy * norm_ratio;
                            } else if start_y - dy < 0.0 && ny < start_y {
                                dy = start_y.max(min_span);
                                dx = dy * norm_ratio;
                            }
                        }
                        let x = if nx >= start_x { start_x } else { start_x - dx };
                        let y = if ny >= start_y { start_y } else { start_y - dy };
                        this.editor_edits.crop = CropRect { x, y, w: dx, h: dy }.clamped();
                    }
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.editor_crop_drag = None;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.editor_crop_drag = None;
                }),
            )
            .on_mouse_up(
                MouseButton::Right,
                cx.listener(|this, _, _, _| {
                    this.editor_crop_drag = None;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Right,
                cx.listener(|this, _, _, _| {
                    this.editor_crop_drag = None;
                }),
            )
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(|this, _, _, _| {
                    this.editor_crop_drag = None;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Middle,
                cx.listener(|this, _, _, _| {
                    this.editor_crop_drag = None;
                }),
            )
            .child(crop_image_layer);

        let zoom_bar = div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .id("ed-zoom-out")
                    .w(px(24.0))
                    .h(px(24.0))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let (nz, npx, npy) = zoom_editor_at(
                            this.editor_zoom,
                            this.editor_pan_x,
                            this.editor_pan_y,
                            this.editor_zoom / 1.25,
                            stage_box_left + stage_box_w * 0.5,
                            stage_box_top + stage_box_h * 0.5,
                            stage_box_left,
                            stage_box_top,
                            stage_box_w,
                            stage_box_h,
                            base_w,
                            base_h,
                        );
                        this.editor_zoom = nz;
                        this.editor_pan_x = npx;
                        this.editor_pan_y = npy;
                        cx.notify();
                    }))
                    .child("−"),
            )
            .child(
                div()
                    .id("ed-zoom-reset")
                    .h(px(24.0))
                    .px_2()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .text_color(if zoom > EDITOR_MIN_ZOOM + 1e-4 {
                        rgb(palette.accent)
                    } else {
                        rgb(palette.text_muted)
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.editor_zoom = EDITOR_MIN_ZOOM;
                        this.editor_pan_x = 0.0;
                        this.editor_pan_y = 0.0;
                        cx.notify();
                    }))
                    .child(format!("{zoom_pct}%")),
            )
            .child(
                div()
                    .id("ed-zoom-in")
                    .w(px(24.0))
                    .h(px(24.0))
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let (nz, npx, npy) = zoom_editor_at(
                            this.editor_zoom,
                            this.editor_pan_x,
                            this.editor_pan_y,
                            this.editor_zoom * 1.25,
                            stage_box_left + stage_box_w * 0.5,
                            stage_box_top + stage_box_h * 0.5,
                            stage_box_left,
                            stage_box_top,
                            stage_box_w,
                            stage_box_h,
                            base_w,
                            base_h,
                        );
                        this.editor_zoom = nz;
                        this.editor_pan_x = npx;
                        this.editor_pan_y = npy;
                        cx.notify();
                    }))
                    .child("+"),
            );

        let pan_hint = if zoom > EDITOR_MIN_ZOOM + 1e-4 {
            locale.pick(
                " · 右键拖动平移",
                " · 右鍵拖曳平移",
                " · Right-drag to pan",
                " · 右ドラッグで移動",
            )
        } else {
            ""
        };

        let right = div()
            .w(px(right_w))
            .h(px(right_h))
            .pt(px(16.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(crop_stage)
            .child(
                div()
                    .w(px(stage_box_w))
                    .h(px(26.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().text_color(rgb(palette.text_muted)).child(format!(
                        "{out_cw} × {out_ch} px · {}{pan_hint}",
                        edits.crop_aspect.label(locale)
                    )))
                    .child(zoom_bar),
            );

        let card = div()
            .id("editor-dialog-card")
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .w(px(dialog_w))
            .h(px(dialog_h))
            .rounded_xl()
            .bg(rgb(palette.surface_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .flex()
            .flex_col()
            .text_xs()
            .text_color(rgb(palette.text_primary))
            .child(
                div()
                    .h(px(52.0))
                    .px_5()
                    .border_b_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(locale.pick("编辑", "編輯", "Edit", "編集")),
                    )
                    .child(
                        div()
                            .id("editor-close-btn")
                            .w(px(28.0))
                            .h(px(28.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .cursor_pointer()
                            .hover(move |style| style.bg(rgb(palette.hover_bg)))
                            .on_click(cx.listener(|this, _, _, cx| this.close_editor_dialog(cx)))
                            .child(
                                svg()
                                    .path("icons/x.svg")
                                    .size(px(14.0))
                                    .text_color(rgb(palette.text_muted)),
                            ),
                    ),
            )
            .child(div().flex().h(px(right_h)).child(left).child(right))
            .child(
                div()
                    .h(px(60.0))
                    .px_5()
                    .border_t_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .items_center()
                    .justify_end()
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                div()
                                    .id("editor-cancel-btn")
                                    .h(px(34.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(palette.border_color))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| this.close_editor_dialog(cx)),
                                    )
                                    .child(locale.pick("取消", "取消", "Cancel", "キャンセル")),
                            )
                            .child(
                                div()
                                    .id("editor-to-export-btn")
                                    .h(px(34.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(palette.border_color))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_export_dialog(true, cx);
                                    }))
                                    .child(locale.pick(
                                        "转换格式…",
                                        "轉換格式…",
                                        "Convert…",
                                        "形式変換…",
                                    )),
                            )
                            .child(
                                div()
                                    .id("editor-save-png-btn")
                                    .h(px(34.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(palette.border_color))
                                    .cursor_pointer()
                                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.quick_save_edited_png(cx)
                                        }),
                                    )
                                    .child(if self.editor_saving {
                                        locale.pick("保存中…", "儲存中…", "Saving…", "保存中…")
                                    } else {
                                        locale.pick("保存", "儲存", "Save", "保存")
                                    }),
                            )
                            .child(
                                div()
                                    .id("editor-copy-btn")
                                    .h(px(34.0))
                                    .px_5()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_lg()
                                    .bg(rgb(palette.accent))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(primary_fg))
                                    .cursor_pointer()
                                    .hover(move |style| style.opacity(0.9))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.copy_edited_to_clipboard(cx)
                                    }))
                                    .child(locale.pick("复制", "複製", "Copy", "コピー")),
                            ),
                    ),
            );

        div()
            .id("editor-dialog-backdrop")
            .absolute()
            .inset_0()
            .bg(overlay_bg)
            .flex()
            .items_center()
            .justify_center()
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_editor_dialog(cx)),
            )
            .child(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_pan_clamps_to_zero_when_fitting_and_bounds_when_zoomed() {
        assert_eq!(
            clamp_editor_pan(50.0, -30.0, 400.0, 300.0, 600.0, 400.0),
            (0.0, 0.0)
        );
        assert_eq!(
            clamp_editor_pan(500.0, -500.0, 1200.0, 800.0, 600.0, 400.0),
            (300.0, -200.0)
        );
    }

    #[test]
    fn editor_zoom_anchors_cursor_and_resets_pan_at_min_zoom() {
        // 600x400 舞台，图片初始 600x400，鼠标位于舞台中心右侧 +100px
        let (z, px_off, py_off) = zoom_editor_at(
            1.0, 0.0, 0.0, 2.0, 400.0, 200.0, 0.0, 0.0, 600.0, 400.0, 600.0, 400.0,
        );
        assert!((z - 2.0).abs() < 1e-4);
        assert!((px_off - (-100.0)).abs() < 1e-3);
        assert!(py_off.abs() < 1e-3);

        // 缩回 1.0 时平移归零
        let (z_back, px_back, py_back) = zoom_editor_at(
            z, px_off, py_off, 0.8, 400.0, 200.0, 0.0, 0.0, 600.0, 400.0, 600.0, 400.0,
        );
        assert!((z_back - 1.0).abs() < 1e-4);
        assert_eq!((px_back, py_back), (0.0, 0.0));
    }
}
