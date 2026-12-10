use dioxus::prelude::*;
use studio_geometry::{Circle, Geometry2, Point2, Rect, Segment2};
use studio_render::{
    Color, RenderItem, RenderPrimitive, RenderScene, RenderStyle, ScreenPoint, ScreenStyle,
    Viewport, YAxisDirection,
};

const CANVAS_WIDTH: usize = 1200;
const CANVAS_HEIGHT: usize = 800;

pub fn render() -> Element {
    let mut active_tool = use_signal(|| "Select");
    let mut zoom = use_signal(|| 1.0_f64);
    let zoom_level = *zoom.read();
    let primitives = sample_primitives(zoom_level);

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
                    span { style: "font-size:12px;font-weight:600;", "Untitled drawing" }
                    span { style: "font-size:10px;color:#8291a7;", "Unsaved project" }
                }
                nav {
                    style: "display:flex;align-items:center;gap:18px;margin-left:12px;color:#aebbd0;font-size:12px;",
                    span { "File" }
                    span { "Edit" }
                    span { "View" }
                    span { "Draw" }
                    span { "Help" }
                }
                div { style: "flex:1;" }
                span { style: "font-size:11px;color:#7f91a9;", "MILLIMETERS" }
                span { style: "padding:6px 10px;border:1px solid #344154;border-radius:6px;font-size:11px;color:#dce6f4;", "LOCAL PROJECT" }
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
                        span { style: "font-size:11px;color:#dce6f4;font-weight:600;", "Drawing 1" }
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
                        span { "READY" }
                        span { "·" }
                        span { "5 OBJECTS" }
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
                        PropertyRow { label: "Name", value: "Untitled drawing" }
                        PropertyRow { label: "Discipline", value: "Architecture" }
                        PropertyRow { label: "Units", value: "Millimeters" }
                        PropertyRow { label: "Objects", value: "5" }
                    }
                    section {
                        style: "padding:16px;",
                        h3 { style: "margin:0 0 12px;font-size:11px;letter-spacing:1px;color:#b9c7da;", "LAYERS" }
                        LayerRow { name: "Walls", color: "#4db6e5" }
                        LayerRow { name: "Dimensions", color: "#d9a85b" }
                        LayerRow { name: "Guides", color: "#8b9bb0" }
                    }
                    div { style: "flex:1;" }
                    div {
                        style: "padding:12px 16px;border-top:1px solid #2a3546;color:#687990;font-size:9px;",
                        "ENGINEERING STUDIO  ·  M9"
                    }
                }
            }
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
fn PropertyRow(label: &'static str, value: &'static str) -> Element {
    rsx! {
        div {
            style: "display:flex;justify-content:space-between;gap:8px;margin:9px 0;font-size:10px;",
            span { style: "color:#7f91a9;", "{label}" }
            span { style: "color:#d4deeb;text-align:right;", "{value}" }
        }
    }
}

#[component]
fn LayerRow(name: &'static str, color: &'static str) -> Element {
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

fn sample_primitives(zoom: f64) -> studio_core::Result<Vec<RenderPrimitive>> {
    let blue = Color::new(0.30, 0.72, 0.92, 1.0)?;
    let amber = Color::new(0.88, 0.65, 0.32, 1.0)?;
    let muted = Color::new(0.48, 0.62, 0.76, 1.0)?;
    let wall = RenderStyle::new(blue, None, 1.2)?;
    let detail = RenderStyle::new(amber, None, 0.8)?;
    let guide = RenderStyle::new(muted, None, 0.6)?;
    let mut scene = RenderScene::new();

    scene.add(RenderItem::new(
        Geometry2::Rectangle(Rect::new(Point2::new(-180.0, -110.0)?, 360.0, 220.0)?),
        wall,
    ));
    scene.add(RenderItem::new(
        Geometry2::Segment(Segment2::new(
            Point2::new(0.0, -110.0)?,
            Point2::new(0.0, 110.0)?,
        )?),
        wall,
    ));
    scene.add(RenderItem::new(
        Geometry2::Segment(Segment2::new(
            Point2::new(-180.0, 0.0)?,
            Point2::new(-35.0, 0.0)?,
        )?),
        detail,
    ));
    scene.add(RenderItem::new(
        Geometry2::Circle(Circle::new(Point2::new(95.0, 48.0)?, 28.0)?),
        detail,
    ));
    scene.add(RenderItem::new(
        Geometry2::Polyline(studio_geometry::Polyline2::new(vec![
            Point2::new(-150.0, -72.0)?,
            Point2::new(-92.0, -72.0)?,
            Point2::new(-92.0, -25.0)?,
            Point2::new(-150.0, -25.0)?,
        ])?),
        guide,
    ));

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
