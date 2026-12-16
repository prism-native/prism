use std::sync::{Arc, Mutex};

use prism_core::ElementId;
use rquickjs::Ctx;

use crate::SharedState;

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_test_layout", move |w: f64, h: f64| {
            s.lock().unwrap().tree.compute_layout(w as f32, h as f32);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_test_get_rect", move |id: f64| -> String {
            match s.lock().unwrap().tree.get_computed_rect(id as ElementId) {
                Some([x, y, w, h]) => serde_json::json!({
                    "x": x, "y": y, "width": w, "height": h
                })
                .to_string(),
                None => "null".to_string(),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_test_snapshot", move || -> String {
            let guard = s.lock().unwrap();
            let items: Vec<serde_json::Value> = guard
                .tree
                .paint_items()
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "id": p.id,
                        "kind": format!("{:?}", p.kind),
                        "x": p.x,
                        "y": p.y,
                        "width": p.width,
                        "height": p.height,
                        "text": p.text,
                    })
                })
                .collect();
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_test_a11y_tree", move || -> String {
            let guard = s.lock().unwrap();
            let nodes = prism_core::build_a11y_tree(&guard.tree);
            serde_json::to_string(&nodes).unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_test_type", move |id: f64,
                                              text: String|
              -> String {
            let mut guard = s.lock().unwrap();
            guard.tree.set_focused(Some(id as ElementId));
            guard
                .tree
                .input_insert_text(&text)
                .map(|(_, v)| v)
                .unwrap_or_default()
        });
    }

    Ok(())
}
