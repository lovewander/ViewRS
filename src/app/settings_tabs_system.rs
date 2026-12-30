//! 设置中心「默认应用」及「关于与更新」标签页。

#[cfg(target_os = "windows")]
use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, Window, div, img, px, rgb, svg,
};

use super::ViewRsApp;
use super::theme::ThemePalette;
use super::widgets::{settings_cell_divider, settings_switch_pill};
use crate::associations;
use crate::i18n::Locale;
use crate::metadata::open_map_url;
use crate::updater;

impl ViewRsApp {
    #[allow(clippy::too_many_lines)]
    pub(super) fn render_settings_assoc_tab(
        &self,
        mut content: Stateful<Div>,
        palette: ThemePalette,
        primary_fg: u32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let locale = self.locale();

        let total = self.assoc_items.len();
        let selected_count = self.assoc_selected.len();

        let quick_btn =
            |id: &'static str,
             label: &'static str,
             on_click: fn(&mut ViewRsApp, &mut Context<ViewRsApp>)| {
                div()
                    .id(id)
                    .min_h(px(24.0))
                    .py_0p5()
                    .px_2p5()
                    .rounded_full()
                    .cursor_pointer()
                    .bg(rgb(palette.surface_bg))
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .hover(move |s| s.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(palette.text_primary))
                    .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
                    .child(label)
            };

        let mut assoc_grid = div()
            .id("assoc-grid")
            .w_full()
            .p_3()
            .grid()
            .grid_cols(3)
            .gap_1p5();

        let mut has_raw_group = false;
        let mut raw_details_grid: Option<Stateful<Div>> = None;
        if self.assoc_loading && self.assoc_items.is_empty() {
            assoc_grid = div()
                .id("assoc-grid")
                .w_full()
                .py_6()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(palette.text_muted))
                .child(locale.pick(
                    "正在读取关联状态…",
                    "正在讀取關聯狀態…",
                    "Checking file associations…",
                    "関連付け状態を読み込み中…",
                ));
        } else {
            let mut raw_items = Vec::new();
            for (idx, item) in self.assoc_items.iter().enumerate() {
                if crate::raw_preview::is_raw_extension(item.ext) {
                    raw_items.push(item);
                    continue;
                }
                let checked = self.assoc_selected.contains(item.ext);
                let ext_tile = item.ext.to_owned();
                let handler_color = if item.is_default {
                    palette.accent
                } else {
                    palette.text_muted
                };

                assoc_grid = assoc_grid.child(
                    div()
                        .id(("assoc-item", idx))
                        .min_w_0()
                        .min_h(px(32.0))
                        .px_2p5()
                        .py_1()
                        .rounded_lg()
                        .cursor_pointer()
                        .bg(rgb(if checked {
                            palette.hover_bg
                        } else {
                            palette.canvas_bg
                        }))
                        .border_1()
                        .border_color(rgb(if checked {
                            palette.accent
                        } else {
                            palette.border_color
                        }))
                        .hover(move |s| s.bg(rgb(palette.hover_bg)))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1p5()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.assoc_selected.contains(&ext_tile) {
                                this.assoc_selected.remove(&ext_tile);
                            } else {
                                this.assoc_selected.insert(ext_tile.clone());
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if checked {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(rgb(if checked {
                                    palette.accent
                                } else {
                                    palette.text_primary
                                }))
                                .child(format!(".{}", item.ext)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(handler_color))
                                .truncate()
                                .max_w(px(64.0))
                                .child(item.current_handler.clone()),
                        ),
                );
            }

            if !raw_items.is_empty() {
                has_raw_group = true;
                let raw_total = raw_items.len();
                let raw_selected = raw_items
                    .iter()
                    .filter(|item| self.assoc_selected.contains(item.ext))
                    .count();
                let raw_defaults = raw_items.iter().filter(|item| item.is_default).count();
                let all_checked = raw_selected == raw_total;
                let any_checked = raw_selected > 0;
                let raw_status = if raw_defaults == raw_total {
                    "ViewRS".to_owned()
                } else if raw_selected > 0 && raw_selected < raw_total {
                    format!("{raw_selected}/{raw_total}")
                } else if raw_defaults > 0 {
                    format!("{raw_defaults}/{raw_total}")
                } else {
                    locale
                        .pick("共 {n} 项", "共 {n} 項", "{n} exts", "{n} 形式")
                        .replace("{n}", &raw_total.to_string())
                };
                let status_color = if raw_defaults == raw_total {
                    palette.accent
                } else {
                    palette.text_muted
                };

                assoc_grid = assoc_grid.child(
                    div()
                        .id("assoc-item-raw-group")
                        .min_w_0()
                        .min_h(px(32.0))
                        .px_2p5()
                        .py_1()
                        .rounded_lg()
                        .cursor_pointer()
                        .bg(rgb(if any_checked {
                            palette.hover_bg
                        } else {
                            palette.canvas_bg
                        }))
                        .border_1()
                        .border_color(rgb(if any_checked {
                            palette.accent
                        } else {
                            palette.border_color
                        }))
                        .hover(move |s| s.bg(rgb(palette.hover_bg)))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_1p5()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if all_checked {
                                for &ext in crate::raw_preview::RAW_EXTENSIONS {
                                    this.assoc_selected.remove(ext);
                                }
                            } else {
                                for &ext in crate::raw_preview::RAW_EXTENSIONS {
                                    this.assoc_selected.insert(ext.to_owned());
                                }
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(if any_checked {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::MEDIUM
                                })
                                .text_color(rgb(if any_checked {
                                    palette.accent
                                } else {
                                    palette.text_primary
                                }))
                                .child("RAW"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(status_color))
                                .truncate()
                                .max_w(px(64.0))
                                .child(raw_status),
                        ),
                );

                if self.assoc_expand_raw {
                    let mut sub_grid = div()
                        .id("assoc-raw-details-grid")
                        .w_full()
                        .px_3()
                        .pb_3()
                        .pt_2()
                        .grid()
                        .grid_cols(3)
                        .gap_1p5();
                    for (r_idx, item) in raw_items.into_iter().enumerate() {
                        let checked = self.assoc_selected.contains(item.ext);
                        let ext_tile = item.ext.to_owned();
                        let handler_color = if item.is_default {
                            palette.accent
                        } else {
                            palette.text_muted
                        };
                        sub_grid = sub_grid.child(
                            div()
                                .id(("assoc-raw-sub", r_idx))
                                .min_w_0()
                                .min_h(px(30.0))
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .cursor_pointer()
                                .bg(rgb(if checked {
                                    palette.hover_bg
                                } else {
                                    palette.canvas_bg
                                }))
                                .border_1()
                                .border_color(rgb(if checked {
                                    palette.accent
                                } else {
                                    palette.border_color
                                }))
                                .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_1()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if this.assoc_selected.contains(&ext_tile) {
                                        this.assoc_selected.remove(&ext_tile);
                                    } else {
                                        this.assoc_selected.insert(ext_tile.clone());
                                    }
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(if checked {
                                            palette.accent
                                        } else {
                                            palette.text_primary
                                        }))
                                        .child(format!(".{}", item.ext)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(handler_color))
                                        .truncate()
                                        .max_w(px(60.0))
                                        .child(item.current_handler.clone()),
                                ),
                        );
                    }
                    raw_details_grid = Some(sub_grid);
                }
            }
        }

        let mut assoc_card = div()
            .flex_shrink_0()
            .rounded_xl()
            .bg(rgb(palette.surface_bg))
            .border_1()
            .border_color(rgb(palette.border_color))
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(assoc_grid);
        if let Some(sub_grid) = raw_details_grid {
            assoc_card = assoc_card
                .child(div().h(px(1.0)).bg(rgb(palette.border_color)))
                .child(sub_grid);
        }
        let mut footer_left = div().flex().flex_wrap().items_center().gap_2().child(
            div()
                .id("assoc-os-settings-btn")
                .min_h(px(30.0))
                .px_3()
                .py_1()
                .flex_shrink_0()
                .rounded_lg()
                .border_1()
                .border_color(rgb(palette.border_color))
                .bg(rgb(palette.canvas_bg))
                .hover(move |style| style.bg(rgb(palette.hover_bg)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(rgb(palette.text_primary))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open_system_default_apps(cx);
                }))
                .child(locale.pick(
                    "打开系统设置",
                    "開啟系統設定",
                    "System Settings",
                    "システム設定を開く",
                )),
        );
        if has_raw_group {
            footer_left = footer_left.child(
                div()
                    .id("assoc-raw-expand-btn")
                    .min_h(px(30.0))
                    .px_2p5()
                    .py_1()
                    .flex_shrink_0()
                    .rounded_lg()
                    .cursor_pointer()
                    .hover(move |style| style.bg(rgb(palette.hover_bg)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(rgb(palette.text_muted))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.assoc_expand_raw = !this.assoc_expand_raw;
                        cx.notify();
                    }))
                    .child(if self.assoc_expand_raw {
                        locale.pick("收起 RAW ▴", "收起 RAW ▴", "Hide RAW ▴", "RAW を閉じる ▴")
                    } else {
                        locale.pick("RAW 明细 ▾", "RAW 明細 ▾", "RAW details ▾", "RAW 詳細 ▾")
                    }),
            );
        }
        let assoc_card = assoc_card
            .child(div().h(px(1.0)).bg(rgb(palette.border_color)))
            .child(
                div()
                    .min_h(px(48.0))
                    .px_3p5()
                    .py_2()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(footer_left)
                    .child(
                        div()
                            .id("assoc-apply-btn")
                            .min_h(px(30.0))
                            .px_4()
                            .py_1()
                            .flex_shrink_0()
                            .rounded_lg()
                            .bg(rgb(palette.accent))
                            .hover(move |style| style.opacity(0.9))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(primary_fg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.apply_associations(cx);
                            }))
                            .child(if self.assoc_applying {
                                locale.pick("应用中…", "套用中…", "Applying…", "適用中…")
                            } else {
                                locale.pick("应用", "套用", "Apply", "適用")
                            }),
                    ),
            );

        content = content.child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .px_1()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_xs().text_color(rgb(palette.text_muted)).child(
                            match locale {
                                Locale::ZhCn => {
                                    format!("已选 {selected_count} / {total} 项格式")
                                }
                                Locale::ZhTw => {
                                    format!("已選 {selected_count} / {total} 項格式")
                                }
                                Locale::EnUs => {
                                    format!("Selected {selected_count} / {total} formats")
                                }
                                Locale::JaJp => {
                                    format!("{selected_count} / {total} 形式を選択中")
                                }
                            },
                        ))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(quick_btn(
                                    "assoc-common-btn",
                                    locale.pick("常用", "常用", "Common", "よく使う"),
                                    |this, cx| {
                                        this.assoc_selected = associations::common_extensions();
                                        cx.notify();
                                    },
                                ))
                                .child(quick_btn(
                                    "assoc-all-btn",
                                    locale.pick("全选", "全選", "All", "すべて"),
                                    |this, cx| {
                                        this.assoc_selected =
                                            associations::all_supported_extensions();
                                        cx.notify();
                                    },
                                ))
                                .child(quick_btn(
                                    "assoc-none-btn",
                                    locale.pick("清空", "清空", "None", "解除"),
                                    |this, cx| {
                                        this.assoc_selected.clear();
                                        cx.notify();
                                    },
                                ))
                                .child(quick_btn(
                                    "assoc-refresh-btn",
                                    if self.assoc_loading {
                                        locale.pick(
                                            "刷新中…",
                                            "重新整理中…",
                                            "Refreshing…",
                                            "更新中…",
                                        )
                                    } else {
                                        locale.pick("刷新", "重新整理", "Refresh", "更新")
                                    },
                                    |this, cx| {
                                        this.refresh_associations(cx);
                                    },
                                )),
                        ),
                )
                .child(assoc_card)
                .child(
                    div()
                        .px_1()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child(locale.pick(
                            "未占用格式点「应用」立即生效；已被系统占用的格式（如 JPG/PNG）需在系统设置中手动确认。",
                            "未佔用格式點「套用」立即生效；已被系統佔用的格式（如 JPG/PNG）需在系統設定中手動確認。",
                            "Unclaimed formats apply immediately; formats locked by the OS (e.g. JPG/PNG) require manual confirmation in System Settings.",
                            "未関連付けの形式は「適用」で即座に反映されます。OS に固定された形式（JPG/PNG など）はシステム設定で手動確認が必要です。",
                        )),
                ),
        );

        #[cfg(target_os = "windows")]
        {
            let has_thumb_dll = associations::thumbnail_provider_dll_path().is_some();
            let thumb_title = locale.pick(
                "Windows 资源管理器缩略图",
                "Windows 檔案總管縮圖",
                "Windows Explorer Thumbnails",
                "Windows エクスプローラーのサムネイル",
            );

            let render_group_chips = |groups: &'static [associations::ThumbFormatGroup]| {
                let mut wrap = div().flex().flex_wrap().items_center().gap_1p5();
                for g in groups {
                    let is_on = g
                        .exts
                        .iter()
                        .all(|ext| self.thumb_enabled_exts.contains(*ext));
                    let chip_exts = g.exts;
                    wrap = wrap.child(
                        div()
                            .id(g.id)
                            .min_h(px(28.0))
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .bg(rgb(if is_on {
                                palette.hover_bg
                            } else {
                                palette.canvas_bg
                            }))
                            .border_1()
                            .border_color(rgb(if is_on {
                                palette.accent
                            } else {
                                palette.border_color
                            }))
                            .hover(move |s| s.bg(rgb(palette.hover_bg)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let mut next = this.thumb_enabled_exts.clone();
                                if is_on {
                                    for ext in chip_exts {
                                        next.remove(*ext);
                                    }
                                } else {
                                    for ext in chip_exts {
                                        next.insert((*ext).to_owned());
                                    }
                                }
                                this.apply_thumbnail_extensions(next, cx);
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(if is_on {
                                        FontWeight::MEDIUM
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(rgb(if is_on {
                                        palette.accent
                                    } else {
                                        palette.text_muted
                                    }))
                                    .child(g.label),
                            ),
                    );
                }
                wrap
            };

            let thumb_card = div()
                .id("assoc-win-thumb-card")
                .flex_shrink_0()
                .w_full()
                .rounded_xl()
                .bg(rgb(palette.surface_bg))
                .border_1()
                .border_color(rgb(palette.border_color))
                .flex()
                .flex_col()
                .child(
                    div()
                        .px_3p5()
                        .py_2()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette.text_primary))
                                        .child(thumb_title),
                                )
                                .when(!has_thumb_dll, |d| {
                                    d.child(div().text_xs().text_color(rgb(0xe57373)).child(
                                        locale.pick(
                                            "未找到 viewrs_thumb.dll",
                                            "找不到 viewrs_thumb.dll",
                                            "DLL missing",
                                            "DLL 未検出",
                                        ),
                                    ))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .child(quick_btn(
                                    "thumb-rec-btn",
                                    locale.pick("推荐", "推薦", "Recommended", "推奨"),
                                    |this, cx| {
                                        this.apply_thumbnail_extensions(
                                            associations::recommended_thumbnail_extensions(),
                                            cx,
                                        );
                                    },
                                ))
                                .child(quick_btn(
                                    "thumb-all-btn",
                                    locale.pick("全选", "全選", "All", "すべて"),
                                    |this, cx| {
                                        this.apply_thumbnail_extensions(
                                            associations::all_thumbnail_extensions(),
                                            cx,
                                        );
                                    },
                                ))
                                .child(quick_btn(
                                    "thumb-off-btn",
                                    locale.pick("关闭", "關閉", "Off", "オフ"),
                                    |this, cx| {
                                        this.apply_thumbnail_extensions(
                                            std::collections::BTreeSet::new(),
                                            cx,
                                        );
                                    },
                                )),
                        ),
                )
                .child(div().h(px(1.0)).bg(rgb(palette.border_color)))
                .child(
                    div()
                        .px_3p5()
                        .py_2p5()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .child(div().text_xs().text_color(rgb(palette.text_muted)).child(
                                    locale.pick("扩展格式", "擴充格式", "Extended", "拡張形式"),
                                ))
                                .child(render_group_chips(associations::THUMB_EXTENDED_GROUPS)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .child(div().text_xs().text_color(rgb(palette.text_muted)).child(
                                    locale.pick("常见格式", "常見格式", "Common", "一般形式"),
                                ))
                                .child(render_group_chips(associations::THUMB_COMMON_GROUPS)),
                        ),
                );

            content = content.child(thumb_card);
        }

        content
    }

    pub(super) fn render_settings_about_tab(
        &self,
        mut content: Stateful<Div>,
        palette: ThemePalette,
        primary_fg: u32,
        has_update: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let locale = self.locale();
        let switch_pill =
            |id: &'static str,
             on: bool,
             on_toggle: fn(&mut ViewRsApp, &mut Window, &mut Context<ViewRsApp>)| {
                settings_switch_pill(id, on, palette, primary_fg, on_toggle, cx)
            };
        let cell_divider = || settings_cell_divider(palette);

        let update_btn_label = if self.update_checking {
            locale
                .pick("检查中…", "檢查中…", "Checking…", "確認中…")
                .to_owned()
        } else if let Some(ref u) = self.available_update {
            format!(
                "{} v{}",
                locale.pick("更新", "更新", "Update", "更新"),
                u.version
            )
        } else {
            locale
                .pick(
                    "检查更新",
                    "檢查更新",
                    "Check for Updates",
                    "アップデートを確認",
                )
                .to_owned()
        };

        content = content
            .child(
                div()
                    .rounded_xl()
                    .bg(rgb(palette.surface_bg))
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .p_4()
                    .flex()
                    .items_center()
                    .gap_3p5()
                    .child(img("app-icon.png").w(px(44.0)).h(px(44.0)).flex_shrink_0())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette.text_primary))
                                            .child("ViewRS"),
                                    )
                                    .child(
                                        div().text_xs().text_color(rgb(palette.text_muted)).child(
                                            format!(
                                                "v{}  ·  MIT License",
                                                updater::CURRENT_VERSION
                                            ),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.text_primary))
                                    .child("基于 Rust 与 GPUI 构建的极简高速跨平台看图器"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette.text_muted))
                                    .child("A minimalist image viewer built with Rust & GPUI."),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.text_muted))
                            .child(locale.pick(
                                "更新与重置",
                                "更新與重設",
                                "Updates & Reset",
                                "更新とリセット",
                            )),
                    )
                    .child(
                        div()
                            .rounded_xl()
                            .bg(rgb(palette.surface_bg))
                            .border_1()
                            .border_color(rgb(palette.border_color))
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/refresh-cw.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child(locale.pick(
                                                        "自动检查更新",
                                                        "自動檢查更新",
                                                        "Auto-Check Updates",
                                                        "自動でアップデートを確認",
                                                    )),
                                            ),
                                    )
                                    .child(switch_pill(
                                        "settings-auto-update-toggle",
                                        self.settings.auto_check_updates,
                                        |this, _, cx| {
                                            this.settings.auto_check_updates =
                                                !this.settings.auto_check_updates;
                                            this.persist_settings();
                                            cx.notify();
                                        },
                                    )),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/download.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child(locale.pick(
                                                        "软件更新",
                                                        "軟體更新",
                                                        "Software Update",
                                                        "ソフトウェア更新",
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("settings-check-update-btn")
                                            .min_h(px(28.0))
                                            .py_0p5()
                                            .px_3()
                                            .rounded_md()
                                            .cursor_pointer()
                                            .bg(rgb(if has_update {
                                                palette.accent
                                            } else {
                                                palette.canvas_bg
                                            }))
                                            .border_1()
                                            .border_color(rgb(if has_update {
                                                palette.accent
                                            } else {
                                                palette.border_color
                                            }))
                                            .hover(move |s| s.opacity(0.9))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .font_weight(if has_update {
                                                FontWeight::MEDIUM
                                            } else {
                                                FontWeight::NORMAL
                                            })
                                            .text_color(rgb(if has_update {
                                                primary_fg
                                            } else {
                                                palette.text_primary
                                            }))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if this.available_update.is_some() {
                                                    this.start_update_download(cx);
                                                } else {
                                                    this.check_updates_manual(cx);
                                                }
                                            }))
                                            .child(if self.update_downloading {
                                                locale
                                                    .pick(
                                                        "更新中…",
                                                        "更新中…",
                                                        "Updating…",
                                                        "更新中…",
                                                    )
                                                    .to_owned()
                                            } else if self.available_update.is_some() {
                                                locale
                                                    .pick(
                                                        "立即更新",
                                                        "立即更新",
                                                        "Update Now",
                                                        "今すぐ更新",
                                                    )
                                                    .to_owned()
                                            } else {
                                                update_btn_label
                                            }),
                                    ),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/rotate-ccw.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child(locale.pick(
                                                        "恢复默认设置",
                                                        "恢復預設設定",
                                                        "Reset Settings",
                                                        "デフォルト設定に戻す",
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("settings-reset-btn")
                                            .min_h(px(28.0))
                                            .py_0p5()
                                            .px_3()
                                            .rounded_md()
                                            .cursor_pointer()
                                            .bg(rgb(palette.canvas_bg))
                                            .border_1()
                                            .border_color(rgb(palette.border_color))
                                            .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .text_color(rgb(palette.text_primary))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.reset_settings_to_default(cx);
                                            }))
                                            .child(locale.pick(
                                                "重置",
                                                "重設",
                                                "Reset",
                                                "リセット",
                                            )),
                                    ),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2p5()
                                            .child(
                                                svg()
                                                    .path("icons/info.svg")
                                                    .size(px(15.0))
                                                    .text_color(rgb(palette.text_muted)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(rgb(palette.text_primary))
                                                    .child(locale.pick(
                                                        "问题反馈",
                                                        "問題回報",
                                                        "Feedback & Issues",
                                                        "不具合報告",
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("settings-feedback-btn")
                                            .min_h(px(28.0))
                                            .py_0p5()
                                            .px_3()
                                            .rounded_md()
                                            .cursor_pointer()
                                            .bg(rgb(palette.canvas_bg))
                                            .border_1()
                                            .border_color(rgb(palette.border_color))
                                            .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .text_color(rgb(palette.text_primary))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Err(err) = open_map_url(updater::ISSUES_PAGE)
                                                {
                                                    this.show_toast(err, true, cx);
                                                }
                                            }))
                                            .child("GitHub Issues ↗"),
                                    ),
                            )
                            .child(cell_divider())
                            .child(
                                div()
                                    .h(px(48.0))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.text_primary))
                                            .child(locale.pick(
                                                "觉得有帮助？欢迎点颗星支持",
                                                "覺得有幫助？歡迎點顆星支持",
                                                "Find ViewRS useful? Give it a star",
                                                "役に立ったらスターで応援してください",
                                            )),
                                    )
                                    .child(
                                        div()
                                            .id("settings-star-btn")
                                            .min_h(px(28.0))
                                            .py_0p5()
                                            .px_3()
                                            .rounded_md()
                                            .cursor_pointer()
                                            .bg(rgb(palette.canvas_bg))
                                            .border_1()
                                            .border_color(rgb(palette.accent))
                                            .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(palette.accent))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                if let Err(err) = open_map_url(updater::REPO_PAGE) {
                                                    this.show_toast(err, true, cx);
                                                }
                                            }))
                                            .child(locale.pick(
                                                "★ 去点星 ↗",
                                                "★ 去點星 ↗",
                                                "★ Star on GitHub ↗",
                                                "★ スターを付ける ↗",
                                            )),
                                    ),
                            ),
                    ),
            );

        if let Some(ref info) = self.available_update {
            let can_auto = info.can_auto_upgrade();
            let note_lines = updater::format_notes_for_ui(&info.notes);
            let mut update_card = div()
                .rounded_xl()
                .bg(rgb(palette.surface_bg))
                .border_1()
                .border_color(rgb(palette.border_color))
                .p_4()
                .flex()
                .flex_col()
                .gap_2p5()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette.text_primary))
                                        .child(match locale {
                                            Locale::ZhCn => format!("发现新版本 v{}", info.version),
                                            Locale::ZhTw => format!("發現新版本 v{}", info.version),
                                            Locale::EnUs => {
                                                format!("New Version v{}", info.version)
                                            }
                                            Locale::JaJp => {
                                                format!("新バージョン v{} が利用可能", info.version)
                                            }
                                        }),
                                )
                                .child(div().text_xs().text_color(rgb(palette.text_muted)).child(
                                    format!("v{} → v{}", updater::CURRENT_VERSION, info.version),
                                )),
                        )
                        .child(
                            div()
                                .id("settings-update-web-btn")
                                .min_h(px(24.0))
                                .py_0p5()
                                .px_2()
                                .rounded_md()
                                .border_1()
                                .border_color(rgb(palette.border_color))
                                .bg(rgb(palette.canvas_bg))
                                .hover(move |s| s.bg(rgb(palette.hover_bg)))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_update_release_page(cx);
                                }))
                                .child(locale.pick(
                                    "发布页 ↗",
                                    "發佈頁 ↗",
                                    "Release ↗",
                                    "リリース ↗",
                                )),
                        ),
                );

            if !note_lines.is_empty() {
                // 不再设置内层 `max_h` 与独立滚动，避免与外层 `settings-scroll-body` 发生双重滚动打架。
                let mut notes_box = div()
                    .id("settings-update-notes")
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(palette.canvas_bg))
                    .border_1()
                    .border_color(rgb(palette.border_color))
                    .flex()
                    .flex_col()
                    .gap_1p5();
                for (idx, (is_heading, text)) in note_lines.into_iter().enumerate() {
                    if is_heading {
                        let mut h = div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.text_primary))
                            .child(text);
                        if idx > 0 {
                            h = h.pt_1();
                        }
                        notes_box = notes_box.child(h);
                    } else {
                        notes_box = notes_box.child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child(text),
                        );
                    }
                }
                update_card = update_card.child(notes_box);
            }

            if self.update_downloading {
                let (stage, downloaded, total) = self
                    .update_progress
                    .as_ref()
                    .map_or((0, 0, 0), |p| p.snapshot());
                let (status_left, status_right, bar_ratio) = match stage {
                    0 => (
                        locale
                            .pick(
                                "准备下载…",
                                "準備下載…",
                                "Preparing download…",
                                "ダウンロード準備中…",
                            )
                            .to_owned(),
                        String::new(),
                        0.06_f32,
                    ),
                    1 => {
                        let dl_mb = downloaded as f64 / (1024.0 * 1024.0);
                        let dl_prefix =
                            locale.pick("正在下载", "正在下載", "Downloading", "ダウンロード中");
                        if total > 0 {
                            let tot_mb = total as f64 / (1024.0 * 1024.0);
                            let ratio = (downloaded as f32 / total as f32).clamp(0.0, 1.0);
                            (
                                format!("{dl_prefix} · {dl_mb:.1} / {tot_mb:.1} MB"),
                                format!("{:.0}%", ratio * 100.0),
                                ratio,
                            )
                        } else {
                            (
                                format!("{dl_prefix} · {dl_mb:.1} MB"),
                                String::new(),
                                0.35_f32,
                            )
                        }
                    }
                    2 => (
                        locale
                            .pick(
                                "校验安装包…",
                                "校驗安裝包…",
                                "Verifying package…",
                                "パッケージ検証中…",
                            )
                            .to_owned(),
                        "100%".to_owned(),
                        1.0_f32,
                    ),
                    _ => (
                        locale
                            .pick(
                                "正在启动更新…",
                                "正在啟動更新…",
                                "Launching installer…",
                                "インストーラー起動中…",
                            )
                            .to_owned(),
                        "100%".to_owned(),
                        1.0_f32,
                    ),
                };
                update_card = update_card.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .child(div().text_color(rgb(palette.text_muted)).child(status_left))
                                .child(div().text_color(rgb(palette.accent)).child(status_right)),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgb(palette.track_bg))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .h_full()
                                        .w(gpui::relative(bar_ratio))
                                        .rounded_full()
                                        .bg(rgb(palette.accent)),
                                ),
                        ),
                );
            } else if let Some(ref err) = self.update_error {
                update_card =
                    update_card.child(div().text_xs().text_color(rgb(0xe57373)).child(err.clone()));
            }

            let mut footer = div().flex().items_center().gap_3();
            if cfg!(target_os = "windows") && !can_auto {
                footer = footer.justify_between().child(
                    div()
                        .text_xs()
                        .text_color(rgb(palette.text_muted))
                        .child(locale.pick(
                            "便携版请前往下载页下载 .zip 替换更新",
                            "可攜版請前往下載頁下載 .zip 替換更新",
                            "Portable build: download the .zip package to update",
                            "ポータブル版はダウンロードページから .zip を取得して更新してください",
                        )),
                );
            } else {
                footer = footer.justify_end();
            }
            update_card = update_card.child(
                footer.child(
                    div()
                        .id("settings-update-now-btn")
                        .min_h(px(30.0))
                        .py_0p5()
                        .px_4()
                        .flex_shrink_0()
                        .rounded_lg()
                        .bg(rgb(palette.accent))
                        .hover(move |s| s.opacity(0.9))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(primary_fg))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.start_update_download(cx);
                        }))
                        .child(if self.update_downloading {
                            locale.pick("更新中…", "更新中…", "Updating…", "更新中…")
                        } else if can_auto {
                            locale.pick("立即更新", "立即更新", "Update Now", "今すぐ更新")
                        } else {
                            locale.pick("前往下载", "前往下載", "Download", "ダウンロード")
                        }),
                ),
            );

            content = content.child(update_card);
        }
        content
    }

    pub(super) fn render_settings_shortcuts_tab(
        &self,
        mut content: Stateful<Div>,
        palette: ThemePalette,
    ) -> Stateful<Div> {
        use super::shortcuts::{KEYCAP_MONO_FONT, SHORTCUT_GROUPS};

        let locale = self.locale();

        let key_cap = |text: String| {
            div()
                .min_w(px(24.0))
                .min_h(px(22.0))
                .py_0p5()
                .px_1p5()
                .rounded_md()
                .bg(rgb(palette.canvas_bg))
                .border_1()
                .border_color(rgb(palette.border_color))
                .flex()
                .items_center()
                .justify_center()
                .font_family(KEYCAP_MONO_FONT)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(palette.text_primary))
                .child(text)
        };

        for group in SHORTCUT_GROUPS {
            let mut card = div()
                .rounded_xl()
                .bg(rgb(palette.surface_bg))
                .border_1()
                .border_color(rgb(palette.border_color))
                .overflow_hidden()
                .flex()
                .flex_col();

            for (idx, entry) in group.entries.iter().enumerate() {
                if idx > 0 {
                    card = card.child(settings_cell_divider(palette));
                }
                let mut caps = div().flex().items_center().gap_1();
                for token in entry.tokens {
                    if let Some(text) = token.resolve(locale) {
                        caps = caps.child(key_cap(text));
                    } else {
                        caps = caps.child(
                            div()
                                .px_0p5()
                                .text_xs()
                                .text_color(rgb(palette.text_muted))
                                .child("/"),
                        );
                    }
                }
                card = card.child(
                    div()
                        .h(px(40.0))
                        .px_4()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(palette.text_primary))
                                .child(entry.label(locale)),
                        )
                        .child(caps),
                );
            }

            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(palette.text_muted))
                            .child(group.title(locale)),
                    )
                    .child(card),
            );
        }

        content
    }
}
