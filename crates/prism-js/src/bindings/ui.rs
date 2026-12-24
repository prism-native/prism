use std::sync::{Arc, Mutex};

use prism_core::{ElementId, NodeKind, NodeStyle};
use rquickjs::Ctx;

use crate::SharedState;

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_create_node", move |kind: String,
                                                style_json: String,
                                                text: String|
              -> f64 {
            let node_kind = NodeKind::from_str_name(&kind);
            let style: NodeStyle = serde_json::from_str(&style_json).unwrap_or_default();
            let text_opt = if text.is_empty() && !node_kind.is_text_editable() {
                None
            } else {
                Some(text)
            };
            s.lock()
                .unwrap()
                .tree
                .create_node(node_kind, style, text_opt) as f64
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_root", move |id: f64| {
            s.lock().unwrap().tree.set_root(id as ElementId);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_append_child",
            move |parent: f64, child: f64| {
                s.lock()
                    .unwrap()
                    .tree
                    .append_child(parent as ElementId, child as ElementId);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_remove_child",
            move |parent: f64, child: f64| {
                s.lock()
                    .unwrap()
                    .tree
                    .remove_child(parent as ElementId, child as ElementId);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clear_children", move |parent: f64| {
            s.lock().unwrap().tree.clear_children(parent as ElementId);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_text", move |id: f64, text: String| {
            s.lock().unwrap().tree.set_text(id as ElementId, text);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_get_text", move |id: f64| -> String {
            s.lock().unwrap().tree.get_text(id as ElementId)
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_placeholder",
            move |id: f64, text: String| {
                s.lock()
                    .unwrap()
                    .tree
                    .set_placeholder(id as ElementId, text);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_checked", move |id: f64, checked: bool| {
            s.lock().unwrap().tree.set_checked(id as ElementId, checked);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_value", move |id: f64, value: f64| {
            s.lock()
                .unwrap()
                .tree
                .set_value(id as ElementId, value as f32);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_range",
            move |id: f64, min: f64, max: f64, step: f64| {
                s.lock().unwrap().tree.set_range(
                    id as ElementId,
                    min as f32,
                    max as f32,
                    step as f32,
                );
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_secure", move |id: f64, secure: bool| {
            s.lock().unwrap().tree.set_secure(id as ElementId, secure);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_image_src", move |id: f64, src: String| {
            s.lock().unwrap().tree.set_image_src(id as ElementId, src);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_canvas_commands",
            move |id: f64, cmds_json: String| {
                let cmds: Vec<prism_core::CanvasCmd> =
                    serde_json::from_str(&cmds_json).unwrap_or_default();
                s.lock()
                    .unwrap()
                    .tree
                    .set_canvas_commands(id as ElementId, cmds);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_options",
            move |id: f64, options_json: String| {
                let options: Vec<String> = serde_json::from_str(&options_json).unwrap_or_default();
                s.lock().unwrap().tree.set_options(id as ElementId, options);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_selected_index",
            move |id: f64, index: f64| {
                s.lock()
                    .unwrap()
                    .tree
                    .set_selected_index(id as ElementId, index.max(0.0) as usize);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_style",
            move |id: f64, style_json: String| {
                let style: NodeStyle = serde_json::from_str(&style_json).unwrap_or_default();
                s.lock().unwrap().tree.update_style(id as ElementId, style);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_clickable",
            move |id: f64, clickable: bool| {
                s.lock()
                    .unwrap()
                    .tree
                    .set_clickable(id as ElementId, clickable);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_set_aria_label",
            move |id: f64, label: String| {
                s.lock()
                    .unwrap()
                    .tree
                    .set_aria_label(id as ElementId, label);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_role", move |id: f64, role: String| {
            s.lock().unwrap().tree.set_role(id as ElementId, role);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_animate", move |id: f64, spec_json: String| {
            #[derive(serde::Deserialize, Default)]
            #[serde(rename_all = "camelCase")]
            struct AnimSpec {
                translate_x: Option<f32>,
                translate_y: Option<f32>,
                opacity: Option<f32>,
                duration: Option<f32>,
                easing: Option<String>,
            }
            let spec: AnimSpec = serde_json::from_str(&spec_json).unwrap_or_default();
            s.lock().unwrap().tree.animate_node(
                id as ElementId,
                spec.translate_x,
                spec.translate_y,
                spec.opacity,
                spec.duration.unwrap_or(240.0),
                spec.easing.as_deref().unwrap_or("ease-out"),
            );
        });
    }

    Ok(())
}
