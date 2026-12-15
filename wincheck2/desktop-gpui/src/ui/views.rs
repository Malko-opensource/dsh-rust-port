//! The Shell's elements: sidebar, dock, picker popover, folder-error dialog
//! and Settings panel. Every interactive element carries an accessibility
//! role and label (GPUI exposes only annotated nodes).
use crate::model::{
    dock::TabContent,
    picker::{self, PickerView},
    settings,
    sidebar::{GroupNode, SessionNode, UNGROUPED_KEY},
};
use crate::ui::shell::{Shell, copy};
use crate::ui::theme;
use gpui::{AnyElement, Context, Role, SharedString, Window, div, prelude::*, px};

const SIDEBAR_WIDTH: f32 = 260.;

impl Shell {
    pub(crate) fn render_sidebar(&self, groups: &[GroupNode], cx: &mut Context<Self>) -> AnyElement {
        let workspace = self.selected_workspace_title();
        let header = div()
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .child(
                div()
                    .id("workspace-picker-button")
                    .role(Role::Button)
                    .aria_label(SharedString::from(format!("Workspace: {workspace}")))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hover()))
                    .when(self.picker.open, |button| button.bg(theme::selected()))
                    .child(div().text_color(theme::muted()).text_size(px(11.)).child("WORKSPACE"))
                    .child(div().child(SharedString::from(format!("{workspace} ▾"))))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let open = !this.picker.open;
                        this.set_picker_open(open, window, cx);
                    })),
            )
            .child(
                div()
                    .id("new-session")
                    .role(Role::Button)
                    .aria_label(copy::NEW_SESSION)
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .bg(theme::panel())
                    .border_1()
                    .border_color(theme::border())
                    .child(SharedString::from(format!("+ {}", copy::NEW_SESSION)))
                    .on_click(cx.listener(|this, _, window, cx| this.new_session(window, cx))),
            );
        let list = div()
            .id("session-groups")
            .role(Role::List)
            .aria_label("Sessions")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll()
            .px_1()
            .children(groups.iter().map(|group| self.render_group(group, cx)));
        let update = cx.try_global::<crate::ui::app::ShellApp>().and_then(|_| crate::ui::updates::indicator(cx));
        let footer = div().p_2().border_t_1().border_color(theme::border()).flex().flex_col().gap_1().children(update.map(|line| {
            // The optional update status (the original's Web indicator): opens the update prompt.
            div()
                .id("update-indicator")
                .role(Role::Button)
                .aria_label(SharedString::from(line.clone()))
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .text_color(theme::accent())
                .hover(|style| style.bg(theme::hover()))
                .child(SharedString::from(format!("⬆ {line}")))
                .on_click(cx.listener(|_, _, _, cx| crate::ui::updates::open_prompt(false, cx)))
        })).child(
            div()
                .id("settings-trigger")
                .role(Role::Button)
                .aria_label(copy::SETTINGS)
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|style| style.bg(theme::hover()))
                .child(SharedString::from(format!("⚙ {}", copy::SETTINGS)))
                .on_click(cx.listener(|this, _, _, cx| this.open_settings(None, cx))),
        );
        div()
            .id("sidebar")
            .role(Role::Navigation)
            .aria_label("Sidebar")
            .flex()
            .flex_col()
            .w(px(SIDEBAR_WIDTH))
            .h_full()
            .bg(theme::sidebar())
            .border_r_1()
            .border_color(theme::border())
            .child(header)
            .child(list)
            .when(!self.status.is_empty(), |sidebar| {
                sidebar.child(div().px_3().py_1().text_size(px(11.)).text_color(theme::danger()).child(self.status.clone()))
            })
            .child(footer)
            .into_any_element()
    }

    fn render_group(&self, group: &GroupNode, cx: &mut Context<Self>) -> AnyElement {
        let label = if group.key == UNGROUPED_KEY {
            copy::UNGROUPED.to_string()
        } else {
            picker::display_title(&group.label, copy::DEFAULT_WORKSPACE)
        };
        let key = group.key.clone();
        let header = div()
            .id(SharedString::from(format!("group-{}", group.key)))
            .role(Role::Button)
            .aria_label(SharedString::from(format!("{label} ({} sessions)", group.session_count)))
            .aria_expanded(group.expanded)
            .flex()
            .flex_row()
            .gap_1()
            .px_2()
            .py_1()
            .mt_1()
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .when(group.contains_current, |header| header.text_color(theme::accent()))
            .child(div().w(px(12.)).child(if group.expanded { "▾" } else { "▸" }))
            .child(div().flex_1().child(label))
            .child(div().text_color(theme::muted()).child(group.session_count.to_string()))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_group(&key, cx)));
        div()
            .flex()
            .flex_col()
            .child(header)
            .children(group.sessions.iter().map(|session| self.render_session_row(session, cx)))
            .into_any_element()
    }

    fn render_session_row(&self, session: &SessionNode, cx: &mut Context<Self>) -> AnyElement {
        let label = if session.blank {
            copy::NEW_SESSION_ROW.to_string()
        } else if session.title.is_empty() {
            copy::UNTITLED.to_string()
        } else {
            session.title.clone()
        };
        let selected = self.sessions.main_view() == Some(session.id.as_str());
        let id = session.id.clone();
        div()
            .id(SharedString::from(format!("session-{}", session.id)))
            .role(Role::ListItem)
            .aria_label(SharedString::from(if session.running { format!("{label} (running)") } else { label.clone() }))
            .aria_selected(selected)
            .flex()
            .flex_row()
            .items_center()
            .gap_2()
            .pl(px(26.))
            .pr_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .when(selected, |row| row.bg(theme::selected()))
            .when(session.archived, |row| row.text_color(theme::muted()))
            .child(div().flex_1().overflow_hidden().whitespace_nowrap().child(label))
            .when(session.pinned, |row| row.child(div().text_color(theme::muted()).child("📌")))
            .when(session.running, |row| row.child(div().size(px(7.)).rounded_full().bg(theme::running())))
            .on_click(cx.listener(move |this, _, _, cx| this.select_session(&id, cx)))
            .into_any_element()
    }

    pub(crate) fn render_dock(&self, cx: &mut Context<Self>) -> AnyElement {
        let active = self.dock.active.clone();
        let strip = div()
            .id("dock-tabs")
            .role(Role::TabList)
            .aria_label("Open sessions")
            .flex()
            .flex_row()
            .h(px(34.))
            .bg(theme::sidebar())
            .border_b_1()
            .border_color(theme::border())
            .overflow_x_scroll()
            .children(self.dock.tabs.iter().map(|tab| {
                let TabContent::Session(session) = &tab.content;
                let label = self.session_label(session);
                let is_active = active.as_deref() == Some(tab.id.as_str());
                let (focus_id, close_id) = (tab.id.clone(), tab.id.clone());
                div()
                    .id(SharedString::from(format!("tab-{}", tab.id)))
                    .role(Role::Tab)
                    .aria_label(SharedString::from(label.clone()))
                    .aria_selected(is_active)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .border_r_1()
                    .border_color(theme::border())
                    .cursor_pointer()
                    .when(is_active, |tab| tab.bg(theme::SURFACE))
                    .child(div().max_w(px(180.)).overflow_hidden().whitespace_nowrap().child(label.clone()))
                    .child(
                        div()
                            .id(SharedString::from(format!("tab-close-{}", tab.id)))
                            .role(Role::Button)
                            .aria_label(SharedString::from(format!("Close {label}")))
                            .px_1()
                            .rounded_sm()
                            .text_color(theme::muted())
                            .hover(|style| style.bg(theme::hover()))
                            .child("×")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.close_tab(&close_id, cx);
                            })),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dock.focus_tab(&focus_id);
                        let active = this.dock.active_session().map(str::to_owned);
                        this.sessions.set_main_view(active.as_deref());
                        cx.notify();
                    }))
            }));
        let body = match self.dock.active_session() {
            Some(session) => div()
                .id("conversation-placeholder")
                .role(Role::TabPanel)
                .aria_label(SharedString::from(self.session_label(session)))
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_2()
                .text_color(theme::muted())
                .child(div().text_size(px(16.)).text_color(theme::TEXT).child(self.session_label(session)))
                .child("The conversation view arrives in step 3.")
                .child(div().text_size(px(11.)).child(session.to_owned())),
            None => div()
                .id("conversation-placeholder")
                .role(Role::TabPanel)
                .aria_label("No session open")
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .text_color(theme::muted())
                .child("Pick a session in the sidebar, or start a new one."),
        };
        div()
            .id("dock")
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .child(strip)
            .child(body)
            .into_any_element()
    }

    pub(crate) fn render_picker(&self, view: &PickerView, cx: &mut Context<Self>) -> AnyElement {
        let row_height = 30.;
        let rows = div()
            .id("workspace-picker-rows")
            .role(Role::Menu)
            .aria_label("Workspaces")
            .flex()
            .flex_col()
            .when_some(view.max_visible_rows, |rows, max| rows.max_h(px(row_height * max as f32)))
            .overflow_y_scroll()
            .children(view.rows.iter().map(|row| {
                let id = row.id.clone();
                let label = match &row.suffix {
                    Some(suffix) => format!("{} {}", row.title, suffix),
                    None => row.title.clone(),
                };
                div()
                    .id(SharedString::from(format!("pick-{}", row.id)))
                    .role(Role::MenuItem)
                    .aria_label(SharedString::from(label.clone()))
                    .aria_selected(row.selected)
                    .h(px(row_height))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .rounded_md()
                    .when(!row.disabled, |item| item.cursor_pointer().hover(|style| style.bg(theme::hover())))
                    .when(row.disabled, |item| item.text_color(theme::muted()))
                    .child("📁")
                    .child(div().flex_1().overflow_hidden().whitespace_nowrap().child(row.title.clone()))
                    .when_some(row.suffix.clone(), |item, suffix| item.child(div().text_color(theme::muted()).child(suffix)))
                    .when(row.selected, |item| item.child("✓"))
                    .on_click(cx.listener(move |this, _, window, cx| this.picker_select(Some(id.clone()), window, cx)))
            }));
        let add = view.add.map(|disabled| {
            div()
                .id("add-workspace")
                .role(Role::MenuItem)
                .aria_label(copy::ADD_WORKSPACE)
                .h(px(row_height))
                .flex()
                .items_center()
                .px_2()
                .rounded_md()
                .when(view.add_pinned, |add| add.border_t_1().border_color(theme::border()))
                .when(!disabled, |add| add.cursor_pointer().hover(|style| style.bg(theme::hover())))
                .when(disabled, |add| add.text_color(theme::muted()))
                .child(SharedString::from(format!("+ {}", copy::ADD_WORKSPACE)))
                .on_click(cx.listener(|this, _, window, cx| this.picker_select(None, window, cx)))
        });
        div()
            .id("workspace-picker")
            .role(Role::Dialog)
            .aria_label("Choose a workspace")
            .absolute()
            .top(px(62.))
            .left(px(8.))
            .w(px(SIDEBAR_WIDTH + 40.))
            .p_1()
            .flex()
            .flex_col()
            .gap_1()
            .bg(theme::panel())
            .border_1()
            .border_color(theme::border())
            .rounded_lg()
            .shadow_lg()
            .occlude()
            .when(view.show_search, |picker| picker.child(div().p_1().child(self.search.clone())))
            .when(view.loading, |picker| picker.child(div().id("picker-loading").px_2().text_color(theme::muted()).role(Role::Status).child(copy::LOADING)))
            .child(rows)
            .when(view.no_results, |picker| picker.child(div().px_2().py_1().text_color(theme::muted()).child(copy::NO_MATCHES)))
            .children(add)
            .into_any_element()
    }

    pub(crate) fn render_folder_error(&self, message: String, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("folder-error-mask")
            .absolute()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::mask())
            .occlude()
            .child(
                div()
                    .id("folder-error")
                    .role(Role::AlertDialog)
                    .aria_label(copy::FOLDER_ERROR)
                    .w(px(380.))
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .bg(theme::panel())
                    .rounded_lg()
                    .shadow_lg()
                    .child(div().text_size(px(15.)).child(copy::FOLDER_ERROR))
                    .child(div().id("folder-error-message").role(Role::Alert).aria_label(SharedString::from(message.clone())).text_color(theme::danger()).child(message))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap_2()
                            .child(button("folder-error-cancel", copy::CANCEL).on_click(cx.listener(|this, _, _, cx| {
                                this.picker.close_error();
                                cx.notify();
                            })))
                            .child(button("folder-error-retry", copy::CHOOSE_AGAIN).on_click(cx.listener(|this, _, window, cx| {
                                let effect = this.picker.open_flow();
                                this.apply_picker_effect(effect, window, cx);
                            }))),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn render_settings(&self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let rows = self.section_rows();
        let active = self.settings.active(&rows).map(|row| row.id.clone());
        let nav = div()
            .id("settings-nav")
            .role(Role::Navigation)
            .aria_label("Settings sections")
            .flex()
            .flex_col()
            .gap_1()
            .w(px(200.))
            .p_2()
            .bg(theme::sidebar())
            .child(div().id("settings-title").px_2().py_2().text_size(px(15.)).role(Role::Heading).aria_label(copy::SETTINGS).child(copy::SETTINGS))
            .children(rows.iter().map(|row| {
                let id = row.id.clone();
                let is_active = active.as_deref() == Some(row.id.as_str());
                div()
                    .id(SharedString::from(format!("settings-nav-{}", row.id)))
                    .role(Role::Button)
                    .aria_label(SharedString::from(row.label.clone()))
                    .aria_selected(is_active)
                    .flex()
                    .flex_row()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hover()))
                    .when(is_active, |cell| cell.bg(theme::selected()))
                    .child(div().w(px(16.)).text_color(theme::muted()).child(nav_glyph(settings::nav_icon(&row.id))))
                    .child(row.label.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.select(&id);
                        cx.notify();
                    }))
            }));
        let section = rows.iter().find(|row| Some(&row.id) == active.as_ref()).cloned();
        let content = div()
            .id("settings-content")
            .flex()
            .flex_col()
            .flex_1()
            .p_4()
            .gap_2()
            .child(
                div().flex().flex_row().justify_end().child(
                    div()
                        .id("settings-close")
                        .role(Role::Button)
                        .aria_label(copy::CLOSE)
                        .px_2()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|style| style.bg(theme::hover()))
                        .child("✕")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.close();
                            cx.notify();
                        })),
                ),
            )
            .when_some(section, |content, row| {
                content
                    .child(div().id("settings-section-title").text_size(px(18.)).role(Role::Heading).aria_label(SharedString::from(row.label.clone())).child(row.label.clone()))
                    .child(div().text_color(theme::muted()).child("This section's settings arrive with its feature."))
            });
        div()
            .id("settings-overlay")
            .absolute()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("settings-mask")
                    .absolute()
                    .size_full()
                    .bg(theme::mask())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.close();
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("settings-panel")
                    .role(Role::Dialog)
                    .aria_label(copy::SETTINGS)
                    .occlude()
                    .flex()
                    .flex_row()
                    .w(px(760.))
                    .h(px(520.))
                    .bg(theme::panel())
                    .rounded_lg()
                    .shadow_lg()
                    .overflow_hidden()
                    .child(nav)
                    .child(content),
            )
            .into_any_element()
    }
}

fn nav_glyph(icon: &str) -> &'static str {
    match icon {
        "user" => "👤",
        "data" => "◫",
        "agent-preset" => "✦",
        "personalization" => "⧉",
        "archive" => "▤",
        "remote-connection" => "⇄",
        _ => "⚙",
    }
}

fn button(id: &'static str, label: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme::border())
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .child(label)
}
