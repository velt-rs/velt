//! Screenreader-Brücke: Velts Semantik-Baum → AccessKit → VoiceOver / Narrator / Orca.
//!
//! Kostet nichts, solange keine Hilfstechnologie läuft: Erst wenn das System den Baum
//! anfragt, merkt sich der Painter die Rechtecke und die Shell schickt Änderungen.
//!
//! Jedes Fenster hat seinen eigenen Adapter und Baum; ob ein Screenreader zuhört und welche
//! Aktionen anstehen, gilt je Fenster.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use accesskit::{
    Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, Node, NodeId, Rect, Role,
    Toggled, TreeId, TreeInfo, TreeUpdate,
};
use velt_ui::{A11yAction, A11yNode, A11yTree, Role as VRole, Ui};
use winit::window::Window;

/// Was die AccessKit-Rückrufe (beliebiger Thread) für ein Fenster melden.
#[derive(Default)]
struct Shared {
    active: AtomicBool,
    pending: Mutex<Vec<ActionRequest>>,
}

struct Activation(Arc<Shared>);
impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        // Der Baum entsteht im nächsten Frame auf dem UI-Thread (volle Aktualisierung).
        self.0.active.store(true, Ordering::Release);
        crate::wake_ui();
        None
    }
}

struct Actions(Arc<Shared>);
impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        if let Ok(mut q) = self.0.pending.lock() {
            q.push(request);
        }
        crate::wake_ui();
    }
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
struct Deactivation(Arc<Shared>);
impl DeactivationHandler for Deactivation {
    fn deactivate_accessibility(&mut self) {
        self.0.active.store(false, Ordering::Release);
    }
}

pub(crate) struct A11y {
    #[cfg(target_os = "macos")]
    adapter: accesskit_macos::SubclassingAdapter,
    #[cfg(not(target_os = "macos"))]
    adapter: accesskit_winit::Adapter,
    last: Option<(Vec<A11yNode>, u64)>,
    shared: Arc<Shared>,
}

impl A11y {
    /// Muss vor dem ersten `set_visible(true)` laufen.
    #[cfg(target_os = "macos")]
    pub fn new(window: &Window) -> Option<A11y> {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let view = match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::AppKit(h) => h.ns_view.as_ptr(),
            _ => return None,
        };
        let shared = Arc::new(Shared::default());
        // SAFETY: `view` ist der lebende NSView des winit-Fensters; AccessKit hält eine eigene Referenz.
        let adapter = unsafe {
            accesskit_macos::SubclassingAdapter::new(view, Activation(shared.clone()), Actions(shared.clone()))
        };
        Some(A11y { adapter, last: None, shared })
    }

    /// Muss vor dem ersten `set_visible(true)` laufen.
    #[cfg(not(target_os = "macos"))]
    pub fn new(event_loop: &winit::event_loop::ActiveEventLoop, window: &Window) -> Option<A11y> {
        let shared = Arc::new(Shared::default());
        let adapter = accesskit_winit::Adapter::with_direct_handlers(
            event_loop,
            window,
            Activation(shared.clone()),
            Actions(shared.clone()),
            Deactivation(shared.clone()),
        );
        Some(A11y { adapter, last: None, shared })
    }

    pub fn is_active(&self) -> bool {
        self.shared.active.load(Ordering::Acquire)
    }

    /// Fenster-Events an AccessKit (Fokus, Größe) weiterreichen.
    pub fn window_event(&mut self, _window: &Window, event: &winit::event::WindowEvent) {
        #[cfg(target_os = "macos")]
        if let winit::event::WindowEvent::Focused(f) = event
            && let Some(ev) = self.adapter.update_view_focus_state(*f)
        {
            ev.raise();
        }
        #[cfg(not(target_os = "macos"))]
        self.adapter.process_event(_window, event);
    }

    /// Ausstehende Aktionen (VoiceOver „Drücken“, Fokus, Wert setzen) auf der UI ausführen.
    pub fn apply_actions(&self, ui: &mut Ui) -> bool {
        let reqs: Vec<ActionRequest> =
            self.shared.pending.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        let mut any = false;
        for r in reqs {
            let id = r.target_node.0;
            let action = match (r.action, r.data) {
                (Action::Click, _) => A11yAction::Click,
                (Action::Focus, _) => A11yAction::Focus,
                (Action::Increment, _) => A11yAction::Increment,
                (Action::Decrement, _) => A11yAction::Decrement,
                (Action::Blur, _) => A11yAction::Blur,
                (Action::SetValue, Some(ActionData::Value(v))) => A11yAction::SetValue(v.into()),
                _ => continue,
            };
            any |= ui.a11y_action(id, action);
        }
        any
    }

    /// Nach jedem Frame: geänderten Baum melden (nur wenn ein Screenreader zuhört).
    pub fn update(&mut self, ui: &mut Ui, title: &str, scale: f32) {
        let active = self.is_active();
        ui.set_a11y_active(active);
        if !active {
            self.last = None;
            return;
        }
        let tree = ui.a11y_tree(title);
        if self.last.as_ref().is_some_and(|(n, f)| *n == tree.nodes && *f == tree.focus) {
            return;
        }
        let update = to_update(&tree, scale);
        #[cfg(target_os = "macos")]
        if let Some(ev) = self.adapter.update_if_active(|| update) {
            ev.raise();
        }
        #[cfg(not(target_os = "macos"))]
        self.adapter.update_if_active(|| update);
        self.last = Some((tree.nodes, tree.focus));
    }
}

fn role(r: VRole) -> Role {
    match r {
        VRole::Window => Role::Window,
        VRole::Group => Role::Group,
        VRole::Button => Role::Button,
        VRole::Link => Role::Link,
        VRole::CheckBox => Role::CheckBox,
        VRole::Switch => Role::Switch,
        VRole::RadioButton => Role::RadioButton,
        VRole::Slider => Role::Slider,
        VRole::ProgressBar => Role::ProgressIndicator,
        VRole::TextInput => Role::TextInput,
        VRole::PasswordInput => Role::PasswordInput,
        VRole::MultilineTextInput => Role::MultilineTextInput,
        VRole::ComboBox => Role::ComboBox,
        VRole::Label => Role::Label,
        VRole::Heading => Role::Heading,
        VRole::Image => Role::Image,
        VRole::Tab => Role::Tab,
        VRole::TabList => Role::TabList,
        VRole::TabPanel => Role::TabPanel,
        VRole::List => Role::List,
        VRole::ListItem => Role::ListItem,
        VRole::Menu => Role::Menu,
        VRole::MenuItem => Role::MenuItem,
        VRole::Dialog => Role::Dialog,
        VRole::Alert => Role::Alert,
        VRole::Tooltip => Role::Tooltip,
        VRole::ScrollView => Role::ScrollView,
        VRole::Tree => Role::Tree,
        VRole::TreeItem => Role::TreeItem,
        VRole::Grid => Role::Grid,
        VRole::Cell => Role::Cell,
        VRole::Row => Role::Row,
        VRole::ColumnHeader => Role::ColumnHeader,
        VRole::MenuBar => Role::MenuBar,
        VRole::Toolbar => Role::Toolbar,
        VRole::Splitter => Role::Splitter,
        VRole::Status => Role::Status,
        VRole::Navigation => Role::Navigation,
        VRole::SpinButton => Role::SpinButton,
        VRole::ColorWell => Role::ColorWell,
    }
}

/// Velt-Baum → AccessKit-Update (Rechtecke in physischen Pixeln).
pub(crate) fn to_update(tree: &A11yTree, scale: f32) -> TreeUpdate {
    let s = scale as f64;
    let nodes = tree
        .nodes
        .iter()
        .map(|n| {
            let mut node = Node::new(role(n.role));
            let b = n.bounds;
            node.set_bounds(Rect {
                x0: b.x as f64 * s,
                y0: b.y as f64 * s,
                x1: (b.x + b.w) as f64 * s,
                y1: (b.y + b.h) as f64 * s,
            });
            if !n.label.is_empty() {
                // Statischer Text wird als Wert vorgelesen, alles andere als Name.
                if n.role == VRole::Label {
                    node.set_value(n.label.clone());
                } else {
                    node.set_label(n.label.clone());
                }
            }
            if let Some(v) = &n.value {
                node.set_value(v.clone());
            }
            if let Some(d) = &n.description {
                node.set_description(d.clone());
            }
            if let Some(p) = &n.placeholder {
                node.set_placeholder(p.clone());
            }
            if let Some(c) = n.checked {
                node.set_toggled(if c { Toggled::True } else { Toggled::False });
            }
            if let Some(sel) = n.selected {
                node.set_selected(sel);
            }
            if let Some(e) = n.expanded {
                node.set_expanded(e);
            }
            if let Some((v, lo, hi)) = n.range {
                node.set_numeric_value(v as f64);
                node.set_min_numeric_value(lo as f64);
                node.set_max_numeric_value(hi as f64);
            }
            if n.disabled {
                node.set_disabled();
            }
            if n.modal {
                node.set_modal();
            }
            if n.clickable && !n.disabled {
                node.add_action(Action::Click);
            }
            if n.adjustable && !n.disabled {
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
            }
            if n.focusable && !n.disabled {
                node.add_action(Action::Focus);
            }
            if matches!(n.role, VRole::TextInput | VRole::MultilineTextInput) {
                node.add_action(Action::SetValue);
            }
            if !n.children.is_empty() {
                node.set_children(n.children.iter().map(|c| NodeId(*c)).collect::<Vec<_>>());
            }
            (NodeId(n.id), node)
        })
        .collect();
    let mut info = TreeInfo::new(NodeId(tree.root));
    info.toolkit_name = Some("Velt".into());
    info.toolkit_version = Some(env!("CARGO_PKG_VERSION").into());
    TreeUpdate { nodes, tree: Some(info), tree_id: TreeId::ROOT, focus: NodeId(tree.focus) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use velt_core::{Signal, Size};
    use velt_render::{GlyphAtlas, Scene};
    use velt_text::TextSystem;
    use velt_ui::widgets::{Dialog, button_primary, checkbox, input, title};
    use velt_ui::{Cx, Element, col, row, text};

    /// Der Baum muss von AccessKit (wie von VoiceOver/Narrator) ohne Fehler übernommen werden.
    #[test]
    fn tree_is_valid_for_accesskit_consumer() {
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 30.0);
        ui.set_viewport(Size::new(800.0, 600.0), 2.0);
        ui.set_a11y_active(true);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();
        let n = Signal::new(0i32);
        let ok = Signal::new(false);
        let name = Signal::new(String::from("Ada"));
        let open = Signal::new(false);
        let mut view = move |_cx: &mut Cx| -> Element {
            col()
                .full()
                .child(title("Konto"))
                .child(text(n))
                .child(button_primary("Erhöhen").on_click(n.inc()))
                .child(checkbox(ok, "Newsletter"))
                .child(input(name, "Name"))
                .child(Dialog::new(open).title("Dialog").footer(row().child(button_primary("OK"))))
        };
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let tree = ui.a11y_tree("Test");
        let update = to_update(&tree, 2.0);
        let consumer = accesskit_consumer::Tree::new(update, true);
        let state = consumer.state();
        let root = state.root();
        assert_eq!(root.role(), Role::Window);
        let mut seen = Vec::new();
        fn visit(n: accesskit_consumer::NodeRef<'_>, out: &mut Vec<(Role, Option<String>, Option<String>)>) {
            out.push((n.role(), n.label(), n.value()));
            for c in n.children() {
                visit(c, out);
            }
        }
        visit(root, &mut seen);
        assert!(seen.iter().any(|(r, l, _)| *r == Role::Button && l.as_deref() == Some("Erhöhen")), "{seen:?}");
        assert!(seen.iter().any(|(r, l, _)| *r == Role::CheckBox && l.as_deref() == Some("Newsletter")), "{seen:?}");
        assert!(seen.iter().any(|(r, _, v)| *r == Role::TextInput && v.as_deref() == Some("Ada")), "{seen:?}");
        assert!(seen.iter().any(|(r, l, _)| *r == Role::Heading && l.as_deref() == Some("Konto")), "{seen:?}");
    }
}
