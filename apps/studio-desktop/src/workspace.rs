use dioxus::prelude::*;
use std::path::PathBuf;
use studio_core::EngineeringDiscipline;
use studio_document::{Document, DrawingEntity, Layer};
use studio_geometry::{Circle, Geometry2, Point2, Polyline2, Rect, Segment2};
use studio_history::History;
use studio_render::{
    Color, RenderItem, RenderPrimitive, RenderScene, RenderStyle, ScreenPoint, ScreenStyle,
    Viewport, YAxisDirection,
};
use studio_storage::{load_document, save_document};

const CANVAS_WIDTH: usize = 1200;
const CANVAS_HEIGHT: usize = 800;

pub fn render() -> Element {
    let mut active_tool = use_signal(|| "Select");
    let mut zoom = use_signal(|| 1.0_f64);
    let mut history = use_signal(|| History::new(sample_document()));
    let mut selected_entity = use_signal(|| None::<String>);
    let mut project_path = use_signal(|| None::<PathBuf>);
    let mut status = use_signal(|| "Unsaved project".to_string());
    let mut error = use_signal(String::new);
    let zoom_level = *zoom.read();
    let document_snapshot = history.read().current().clone();
    let can_undo = history.read().can_undo();
    let can_redo = history.read().can_redo();
    let selected_id = selected_entity.read().clone();
    let project_name = document_snapshot.name.clone();
    let project_location = project_path
        .read()
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "Unsaved project".to_string());
    let primitives = document_primitives(&document_snapshot, zoom_level, selected_id.as_deref());

    rsx! {
        div {
            style: "display:flex;flex-direction:column;width:100vw;height:100vh;min-width:900px;min-height:600px;background:#10151f;color:#e6edf7;font-family:Inter,system-ui,sans-serif;overflow:hidden;",
            header {
                style: "height:54px;flex-shrink:0;display:flex;align-items:center;gap:26px;padding:0 18px;background:#171f2c;border-bottom:1px solid #2a3546;",
                div {
                    style: "display:flex;align-items:center;gap:10px;font-size:13px;font-weight:800;letter-spacing:1.2px;color:#f4f7fb;",
                    span { style: "display:inline-flex;width:27px;height:27px;align-items:center;justify-content:center;border-radius:7px;background:#1f8cba;color:white;font-size:15px;", "ES" }
                    "ENGINEERING STUDIO"
                }
                div { style: "width:1px;height:24px;background:#344154;" }
                div {
                    style: "display:flex;flex-direction:column;gap:2px;",
                    span { style: "font-size:12px;font-weight:600;", "{project_name}" }
                    span { style: "font-size:10px;color:#8291a7;", "{project_location}" }
                }
                nav {
                    style: "display:flex;align-items:center;gap:7px;margin-left:12px;",
                    FileAction { label: "New", disabled: None, onclick: move |_| {
                        history.set(History::new(empty_document()));
                        selected_entity.set(None);
                        project_path.set(None);
                        status.set("New project".to_string());
                        error.set(String::new());
                    } }
                    FileAction { label: "Open", disabled: None, onclick: move |_| {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Engineering Studio project", &["estudio"])
                            .pick_file()
                        {
                            match load_document(&path) {
                                Ok(loaded) => {
                                    history.set(History::new(loaded));
                                    selected_entity.set(None);
                                    project_path.set(Some(path));
                                    status.set("Project opened".to_string());
                                    error.set(String::new());
                                }
                                Err(problem) => error.set(format!("Open failed: {problem}")),
                            }
                        }
                    } }
                    FileAction { label: "Undo", disabled: Some(!can_undo), onclick: move |_| {
                        let mut state = history.write();
                        if state.undo() {
                            status.set("Undo".to_string());
                            selected_entity.set(None);
                        }
                    } }
                    FileAction { label: "Redo", disabled: Some(!can_redo), onclick: move |_| {
                        let mut state = history.write();
                        if state.redo() {
                            status.set("Redo".to_string());
                            selected_entity.set(None);
                        }
                    } }
                    FileAction { label: "Save", disabled: None, onclick: move |_| {
                        let path = project_path.read().clone().or_else(|| {
                            rfd::FileDialog::new()
                                .add_filter("Engineering Studio project", &["estudio"])
                                .set_file_name("Untitled.estudio")
                                .save_file()
                        });
                        if let Some(path) = path {
                            let mut path = path;
                            if path.extension().and_then(|value| value.to_str()) != Some("estudio") {
                                path.set_extension("estudio");
                            }
                            let snapshot = history.read().current().clone();
                            match save_document(&path, &snapshot) {
                                Ok(()) => {
                                    project_path.set(Some(path));
                                    status.set("Project saved".to_string());
                                    error.set(String::new());
                                }
                                Err(problem) => error.set(format!("Save failed: {problem}")),
                            }
                        }
                    } }
                    FileAction { label: "Save As", disabled: None, onclick: move |_| {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Engineering Studio project", &["estudio"])
                            .set_file_name("Untitled.estudio")
                            .save_file()
                        {
                            let mut path = path;
                            if path.extension().is_none() { path.set_extension("estudio"); }
                            let snapshot = history.read().current().clone();
                            match save_document(&path, &snapshot) {
                                Ok(()) => {
                                    project_path.set(Some(path));
                                    status.set("Project saved".to_string());
                                    error.set(String::new());
                                }
                                Err(problem) => error.set(format!("Save failed: {problem}")),
                            }
                        }
                    } }
                }
                div { style: "flex:1;" }
                span { style: "font-size:11px;color:#7f91a9;", "MILLIMETERS" }
                span { style: "padding:6px 10px;border:1px solid #344154;border-radius:6px;font-size:11px;color:#dce6f4;", "ESTUDIO PROJECT" }
            }
            div {
                style: "display:flex;flex:1;min-height:0;",
                aside {
                    style: "width:72px;flex-shrink:0;display:flex;flex-direction:column;align-items:center;gap:8px;padding:14px 8px;background:#171f2c;border-right:1px solid #2a3546;",
                    ToolButton { label: "Select", glyph: "↖", active: *active_tool.read() == "Select", onclick: move |_| active_tool.set("Select") }
                    ToolButton { label: "Line", glyph: "／", active: *active_tool.read() == "Line", onclick: move |_| active_tool.set("Line") }
                    ToolButton { label: "Rectangle", glyph: "□", active: *active_tool.read() == "Rectangle", onclick: move |_| active_tool.set("Rectangle") }
                    ToolButton { label: "Circle", glyph: "○", active: *active_tool.read() == "Circle", onclick: move |_| active_tool.set("Circle") }
                    ToolButton { label: "Move", glyph: "✥", active: *active_tool.read() == "Move", onclick: move |_| active_tool.set("Move") }
                    ToolButton { label: "Measure", glyph: "⌁", active: *active_tool.read() == "Measure", onclick: move |_| active_tool.set("Measure") }
                    div { style: "flex:1;" }
                    span { style: "font-size:9px;color:#65758c;text-align:center;", "TOOLS" }
                }
                main {
                    style: "display:flex;flex:1;min-width:0;flex-direction:column;background:#0d131d;",
                    div {
                        style: "height:42px;flex-shrink:0;display:flex;align-items:center;gap:12px;padding:0 14px;border-bottom:1px solid #253144;background:#131b28;",
                        span { style: "font-size:11px;color:#dce6f4;font-weight:600;", "{project_name}" }
                        span { style: "font-size:10px;color:#73849b;", "●" }
                        div { style: "flex:1;" }
                        span { style: "font-size:10px;color:#8291a7;", "VIEW" }
                        button {
                            style: "width:27px;height:25px;border:1px solid #354257;border-radius:5px;background:#1b2635;color:#dce6f4;font-size:15px;cursor:pointer;",
                            onclick: move |_| { let current = *zoom.read(); zoom.set((current / 1.2).max(0.25)); },
                            "−"
                        }
                        span { style: "min-width:42px;text-align:center;font-size:11px;color:#dce6f4;", "{zoom_level * 100.0:.0}%"}
                        button {
                            style: "width:27px;height:25px;border:1px solid #354257;border-radius:5px;background:#1b2635;color:#dce6f4;font-size:15px;cursor:pointer;",
                            onclick: move |_| { let current = *zoom.read(); zoom.set((current * 1.2).min(8.0)); },
                            "+"
                        }
                        button {
                            style: "height:25px;padding:0 9px;border:1px solid #354257;border-radius:5px;background:#1b2635;color:#c5d2e4;font-size:10px;cursor:pointer;",
                            onclick: move |_| zoom.set(1.0),
                            "Reset"
                        }
                    }
                    div {
                        style: "position:relative;display:flex;flex:1;min-height:0;padding:12px;",
                        div {
                            style: "position:relative;flex:1;min-width:0;overflow:hidden;border:1px solid #29364a;border-radius:5px;background:#0a1019;",
                            svg {
                                view_box: "0 0 1200 800",
                                width: "100%",
                                height: "100%",
                                preserve_aspect_ratio: "xMidYMid meet",
                                style: "display:block;width:100%;height:100%;",
                                rect { x: "0", y: "0", width: "1200", height: "800", fill: "#0b111b" }
                                path { d: grid_path(), stroke: "#1c293a", stroke_width: "1", fill: "none" }
                                line { x1: "600", y1: "0", x2: "600", y2: "800", stroke: "#344a61", stroke_width: "1.2", stroke_dasharray: "5 7" }
                                line { x1: "0", y1: "400", x2: "1200", y2: "400", stroke: "#344a61", stroke_width: "1.2", stroke_dasharray: "5 7" }
                                circle { cx: "600", cy: "400", r: "4", fill: "#4db6e5" }
                                {match primitives {
                                    Ok(items) => rsx! {
                                        for primitive in items.iter() {
                                            {render_primitive(primitive)}
                                        }
                                    },
                                    Err(_) => rsx! {
                                        text { x: "600", y: "400", text_anchor: "middle", fill: "#fca5a5", font_size: "16", "Unable to render drawing" }
                                    }
                                }}
                            }
                            div {
                                style: "position:absolute;left:14px;top:12px;padding:5px 8px;border:1px solid #2b3a4d;border-radius:4px;background:#111a27cc;color:#8295ad;font-size:10px;pointer-events:none;",
                                "MODEL SPACE  ·  XY"
                            }
                            div {
                                style: "position:absolute;right:14px;bottom:12px;padding:5px 8px;border:1px solid #2b3a4d;border-radius:4px;background:#111a27cc;color:#8295ad;font-size:10px;pointer-events:none;",
                                "GRID  10 mm"
                            }
                        }
                    }
                    footer {
                        style: "height:30px;flex-shrink:0;display:flex;align-items:center;gap:18px;padding:0 14px;border-top:1px solid #263247;background:#131b28;color:#8797ad;font-size:10px;",
                        span { "{status}" }
                        span { "·" }
                        span { "{document_snapshot.entities().len()} OBJECTS" }
                        div { style: "flex:1;" }
                        span { "X: 0.00 mm" }
                        span { "Y: 0.00 mm" }
                        span { "ZOOM {zoom_level * 100.0:.0}%" }
                        span { "MM" }
                    }
                }
                aside {
                    style: "width:250px;flex-shrink:0;display:flex;flex-direction:column;background:#171f2c;border-left:1px solid #2a3546;",
                    section {
                        style: "padding:16px;border-bottom:1px solid #2a3546;",
                        h3 { style: "margin:0 0 14px;font-size:11px;letter-spacing:1px;color:#b9c7da;", "PROPERTIES" }
                        span { style: "display:block;margin-bottom:7px;color:#7f91a9;font-size:10px;", "ACTIVE TOOL" }
                        div { style: "padding:9px 10px;border:1px solid #34465d;border-radius:5px;background:#111a27;color:#e5edf7;font-size:12px;", "{active_tool}" }
                        p { style: "margin:10px 0 0;color:#7f91a9;font-size:10px;line-height:1.5;", "Choose a tool from the left toolbar to change the active drafting command." }
                    }
                    section {
                        style: "padding:16px;border-bottom:1px solid #2a3546;",
                        h3 { style: "margin:0 0 14px;font-size:11px;letter-spacing:1px;color:#b9c7da;", "DOCUMENT" }
                        PropertyRow { label: "Name", value: project_name.clone() }
                        PropertyRow { label: "Discipline", value: format!("{:?}", document_snapshot.discipline) }
                        PropertyRow { label: "Units", value: format!("{:?}", document_snapshot.units) }
                        PropertyRow { label: "Objects", value: document_snapshot.entities().len().to_string() }
                        PropertyRow { label: "Undo", value: if can_undo { "Available".to_string() } else { "—".to_string() } }
                        PropertyRow { label: "Redo", value: if can_redo { "Available".to_string() } else { "—".to_string() } }
                    }
                    section {
                        style: "padding:16px;border-bottom:1px solid #2a3546;",
                        h3 { style: "margin:0 0 12px;font-size:11px;letter-spacing:1px;color:#b9c7da;", "OBJECTS" }
                        for entity in document_snapshot.entities() {
                            EntityRow {
                                id: entity.id().to_string(),
                                selected: selected_id.as_deref() == Some(entity.id()),
                                on_select: move |id| selected_entity.set(Some(id))
                            }
                        }
                        button {
                            disabled: selected_id.is_none(),
                            onclick: move |_| {
                                let selected = selected_entity.read().clone();
                                if let Some(id) = selected {
                                    let deleted = {
                                        let mut state = history.write();
                                        delete_entity(&mut state, &id)
                                    };
                                    if deleted {
                                        selected_entity.set(None);
                                        status.set("Entity deleted".to_string());
                                        error.set(String::new());
                                    }
                                }
                            },
                            style: if selected_id.is_some() {
                                "width:100%;margin-top:10px;padding:7px;border:1px solid #70404a;border-radius:5px;background:#321f29;color:#f3a5ad;font-size:10px;cursor:pointer;"
                            } else {
                                "width:100%;margin-top:10px;padding:7px;border:1px solid #344154;border-radius:5px;background:#151d29;color:#66758a;font-size:10px;cursor:not-allowed;"
                            },
                            "Delete selected"
                        }
                    }
                    section {
                        style: "padding:16px;",
                        h3 { style: "margin:0 0 12px;font-size:11px;letter-spacing:1px;color:#b9c7da;", "LAYERS" }
                        for layer in document_snapshot.layers.iter() {
                            LayerRow { name: layer.name.clone(), color: layer_color(&layer.id).to_string() }
                        }
                    }
                    div { style: "flex:1;" }
                    div {
                        style: "padding:12px 16px;border-top:1px solid #2a3546;color:#687990;font-size:9px;",
                        if !error.read().is_empty() {
                            span { style: "display:block;color:#fca5a5;line-height:1.5;", "{error}" }
                        }
                        "ENGINEERING STUDIO  ·  M14"
                    }
                }
            }
        }
    }
}

#[component]
fn FileAction(
    label: &'static str,
    disabled: Option<bool>,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            disabled: disabled.unwrap_or(false),
            onclick: move |event| onclick.call(event),
            style: if disabled.unwrap_or(false) {
                "padding:6px 9px;border:1px solid #344154;border-radius:5px;background:#151d29;color:#66758a;font-size:10px;cursor:not-allowed;"
            } else {
                "padding:6px 9px;border:1px solid #344154;border-radius:5px;background:#1b2635;color:#c5d2e4;font-size:10px;cursor:pointer;"
            },
            "{label}"
        }
    }
}

#[component]
fn EntityRow(id: String, selected: bool, on_select: EventHandler<String>) -> Element {
    rsx! {
        button {
            onclick: move |_| on_select.call(id.clone()),
            style: if selected {
                "display:block;width:100%;margin:5px 0;padding:7px 8px;text-align:left;border:1px solid #287da3;border-radius:5px;background:#17384b;color:#6bd0ff;font-size:10px;cursor:pointer;"
            } else {
                "display:block;width:100%;margin:5px 0;padding:7px 8px;text-align:left;border:1px solid #344154;border-radius:5px;background:#111a27;color:#c5d2e4;font-size:10px;cursor:pointer;"
            },
            "{id}"
        }
    }
}

#[component]
fn ToolButton(
    label: &'static str,
    glyph: &'static str,
    active: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            title: label,
            onclick: move |event| onclick.call(event),
            style: if active {
                "width:54px;height:52px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:4px;border:1px solid #287da3;border-radius:6px;background:#17384b;color:#6bd0ff;cursor:pointer;"
            } else {
                "width:54px;height:52px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:4px;border:1px solid transparent;border-radius:6px;background:transparent;color:#a5b3c7;cursor:pointer;"
            },
            span { style: "font-size:19px;line-height:20px;", "{glyph}" }
            span { style: "font-size:9px;", "{label}" }
        }
    }
}

#[component]
fn PropertyRow(label: &'static str, value: String) -> Element {
    rsx! {
        div {
            style: "display:flex;justify-content:space-between;gap:8px;margin:9px 0;font-size:10px;",
            span { style: "color:#7f91a9;", "{label}" }
            span { style: "color:#d4deeb;text-align:right;", "{value}" }
        }
    }
}

#[component]
fn LayerRow(name: String, color: String) -> Element {
    rsx! {
        div {
            style: "display:flex;align-items:center;gap:8px;margin:10px 0;font-size:10px;color:#cbd6e5;",
            span { style: "width:8px;height:8px;border-radius:2px;background:{color};" }
            "{name}"
            div { style: "flex:1;" }
            span { style: "color:#71829a;", "●" }
        }
    }
}

fn delete_entity(history: &mut History<Document>, id: &str) -> bool {
    let mut updated = history.current().clone();
    if updated.remove_entity(id).is_none() {
        return false;
    }

    history.record(updated);
    true
}

#[cfg(test)]
mod tests {
    use super::delete_entity;
    use studio_core::EngineeringDiscipline;
    use studio_document::{Document, DrawingEntity, Layer};
    use studio_geometry::{Geometry2, Point2, Segment2};
    use studio_history::History;

    fn document() -> anyhow::Result<Document> {
        let mut document = Document::new("test", "Test", EngineeringDiscipline::Architecture);
        document.add_layer(Layer::new("walls", "Walls")?)?;
        let geometry = Geometry2::Segment(Segment2::new(
            Point2::new(0.0, 0.0)?,
            Point2::new(10.0, 10.0)?,
        )?);
        document.add_entity(DrawingEntity::new("wall-1", "walls", geometry)?)?;
        Ok(document)
    }

    #[test]
    fn deleting_an_entity_can_be_undone_and_redone() -> anyhow::Result<()> {
        let mut history = History::new(document()?);

        assert!(delete_entity(&mut history, "wall-1"));
        assert!(history.current().entity("wall-1").is_none());
        assert!(history.undo());
        assert!(history.current().entity("wall-1").is_some());
        assert!(history.redo());
        assert!(history.current().entity("wall-1").is_none());
        Ok(())
    }

    #[test]
    fn deleting_a_missing_entity_does_not_change_history() -> anyhow::Result<()> {
        let mut history = History::new(document()?);

        assert!(!delete_entity(&mut history, "missing"));
        assert!(!history.can_undo());
        assert!(history.current().entity("wall-1").is_some());
        Ok(())
    }

    #[test]
    fn a_new_deletion_after_undo_clears_redo() -> anyhow::Result<()> {
        let mut document = document()?;
        let geometry = Geometry2::Segment(Segment2::new(
            Point2::new(1.0, 1.0)?,
            Point2::new(5.0, 5.0)?,
        )?);
        document.add_entity(DrawingEntity::new("wall-2", "walls", geometry)?)?;
        let mut history = History::new(document);

        assert!(delete_entity(&mut history, "wall-1"));
        assert!(history.undo());
        assert!(delete_entity(&mut history, "wall-2"));
        assert!(!history.can_redo());
        assert!(history.current().entity("wall-1").is_some());
        assert!(history.current().entity("wall-2").is_none());
        Ok(())
    }
}

fn empty_document() -> Document {
    let mut document = Document::new(
        "new-project",
        "Untitled drawing",
        EngineeringDiscipline::Architecture,
    );
    if let Ok(layer) = Layer::new("walls", "Walls") {
        let _ = document.add_layer(layer);
    }
    document
}

fn sample_document() -> Document {
    let mut document = empty_document();
    if let Ok(layer) = Layer::new("dimensions", "Dimensions") {
        let _ = document.add_layer(layer);
    }
    if let Ok(layer) = Layer::new("guides", "Guides") {
        let _ = document.add_layer(layer);
    }
    let mut add = |id: &str, layer: &str, geometry: Geometry2| {
        if let Ok(entity) = DrawingEntity::new(id, layer, geometry) {
            let _ = document.add_entity(entity);
        }
    };
    if let Ok(rectangle) = Rect::new(
        Point2 {
            x: -180.0,
            y: -110.0,
        },
        360.0,
        220.0,
    ) {
        add("wall-outline", "walls", Geometry2::Rectangle(rectangle));
    }
    if let Ok(segment) = Segment2::new(Point2 { x: 0.0, y: -110.0 }, Point2 { x: 0.0, y: 110.0 }) {
        add("wall-divider", "walls", Geometry2::Segment(segment));
    }
    if let Ok(segment) = Segment2::new(Point2 { x: -180.0, y: 0.0 }, Point2 { x: -35.0, y: 0.0 }) {
        add("dimension-line", "dimensions", Geometry2::Segment(segment));
    }
    if let Ok(circle) = Circle::new(Point2 { x: 95.0, y: 48.0 }, 28.0) {
        add("detail-circle", "dimensions", Geometry2::Circle(circle));
    }
    if let Ok(polyline) = Polyline2::new(vec![
        Point2 {
            x: -150.0,
            y: -72.0,
        },
        Point2 { x: -92.0, y: -72.0 },
        Point2 { x: -92.0, y: -25.0 },
        Point2 {
            x: -150.0,
            y: -25.0,
        },
    ]) {
        add("guide-outline", "guides", Geometry2::Polyline(polyline));
    }
    document
}

fn layer_color(layer_id: &str) -> &'static str {
    match layer_id {
        "walls" => "#4db6e5",
        "dimensions" => "#d9a85b",
        _ => "#8b9bb0",
    }
}

fn document_primitives(
    document: &Document,
    zoom: f64,
    selected_id: Option<&str>,
) -> studio_core::Result<Vec<RenderPrimitive>> {
    let mut scene = RenderScene::new();
    for entity in document.entities() {
        let color = if selected_id == Some(entity.id()) {
            Color::new(0.35, 0.95, 0.78, 1.0)?
        } else {
            match layer_color(entity.layer_id()) {
                "#4db6e5" => Color::new(0.30, 0.72, 0.92, 1.0)?,
                "#d9a85b" => Color::new(0.88, 0.65, 0.32, 1.0)?,
                _ => Color::new(0.48, 0.62, 0.76, 1.0)?,
            }
        };
        let width = if entity.layer_id() == "walls" {
            1.2
        } else {
            0.8
        };
        scene.add(RenderItem::new(
            entity.geometry().clone(),
            RenderStyle::new(color, None, width)?,
        ));
    }
    let viewport = Viewport::new(
        ScreenPoint::new(600.0, 400.0)?,
        1.4 * zoom,
        YAxisDirection::Down,
    )?;
    viewport.render_scene(&scene)
}

fn color_css(color: Color) -> String {
    format!(
        "rgba({}, {}, {}, {})",
        (color.red() * 255.0).round() as u8,
        (color.green() * 255.0).round() as u8,
        (color.blue() * 255.0).round() as u8,
        color.alpha()
    )
}

fn render_primitive(primitive: &RenderPrimitive) -> Element {
    match primitive {
        RenderPrimitive::Point { center, style } => render_point(*center, *style),
        RenderPrimitive::Segment { start, end, style } => rsx! {
            line {
                x1: start.x(),
                y1: start.y(),
                x2: end.x(),
                y2: end.y(),
                stroke: color_css(style.stroke()),
                stroke_width: style.stroke_width(),
                stroke_linecap: "round"
            }
        },
        RenderPrimitive::Rectangle {
            origin,
            width,
            height,
            style,
        } => rsx! {
            rect {
                x: origin.x(),
                y: origin.y(),
                width: *width,
                height: *height,
                stroke: color_css(style.stroke()),
                stroke_width: style.stroke_width(),
                fill: style.fill().map(color_css).unwrap_or_else(|| "none".to_string())
            }
        },
        RenderPrimitive::Circle {
            center,
            radius,
            style,
        } => rsx! {
            circle {
                cx: center.x(),
                cy: center.y(),
                r: *radius,
                stroke: color_css(style.stroke()),
                stroke_width: style.stroke_width(),
                fill: style.fill().map(color_css).unwrap_or_else(|| "none".to_string())
            }
        },
        RenderPrimitive::Polyline { points, style } => {
            let coordinates = points
                .iter()
                .map(|point| format!("{},{}", point.x(), point.y()))
                .collect::<Vec<_>>()
                .join(" ");
            rsx! {
                polyline {
                    points: coordinates,
                    stroke: color_css(style.stroke()),
                    stroke_width: style.stroke_width(),
                    stroke_linejoin: "round",
                    stroke_linecap: "round",
                    fill: style.fill().map(color_css).unwrap_or_else(|| "none".to_string())
                }
            }
        }
    }
}

fn render_point(center: ScreenPoint, style: ScreenStyle) -> Element {
    rsx! {
        circle {
            cx: center.x(),
            cy: center.y(),
            r: style.stroke_width().max(3.0),
            fill: color_css(style.stroke())
        }
    }
}

fn grid_path() -> String {
    let mut path = String::new();
    for x in (0..=CANVAS_WIDTH).step_by(40) {
        path.push_str(&format!("M {x} 0 V {CANVAS_HEIGHT} "));
    }
    for y in (0..=CANVAS_HEIGHT).step_by(40) {
        path.push_str(&format!("M 0 {y} H {CANVAS_WIDTH} "));
    }
    path
}
