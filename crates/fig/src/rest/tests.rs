//! The mapping on a message built in code: a small schema in the compact text form (FigCraft's
//! `.fig` fixture), mapped onto the REST shape and read back with craft-figma-rest.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::RefCell;

use craft_figma_rest::{File, NodeType};
use serde_json::Value;

use super::*;
use crate::kiwi::{Schema, encode};

/// The fixture schema: `enum Name A B …`, `struct|message Name type field, type field[] …`.
/// Message field ids count from 1; enum values from 0.
const SCHEMA: &str = "
enum NodeType NONE DOCUMENT CANVAS GROUP FRAME BOOLEAN_OPERATION VECTOR STAR LINE ELLIPSE RECTANGLE REGULAR_POLYGON ROUNDED_RECTANGLE TEXT SLICE SYMBOL INSTANCE STICKY VARIABLE VARIABLE_SET SHAPE_WITH_TEXT CONNECTOR TABLE
enum PaintType SOLID GRADIENT_LINEAR IMAGE EMOJI
enum ImageScaleMode STRETCH FIT FILL TILE
enum WindingRule NONZERO ODD
enum StyleType NONE FILL TEXT
enum StackMode NONE HORIZONTAL VERTICAL GRID
enum PropType BOOL TEXT
enum VariableField MISSING VISIBLE TEXT_DATA STACK_SPACING
enum DataType BOOLEAN FLOAT STRING ALIAS COLOR PROP_REF EXPRESSION
enum ResolvedType BOOLEAN FLOAT STRING COLOR
enum InteractionType ON_CLICK ON_HOVER
enum ConnectionType NONE INTERNAL_NODE URL BACK CLOSE SET_VARIABLE CONDITIONAL SET_VARIABLE_MODE
enum StrokeCap NONE ROUND SQUARE ARROW_LINES ARROW_EQUILATERAL
enum StrokeJoin MITER BEVEL ROUND
enum VectorMirror NONE ANGLE ANGLE_AND_LENGTH
enum ShapeWithTextType SQUARE ELLIPSE
enum NodePhase CREATED REMOVED
enum ConnectorLineStyle ELBOWED STRAIGHT CURVED
enum ConnectorMagnet NONE AUTO TOP LEFT BOTTOM RIGHT CENTER
enum ExpressionFunction ADDITION SUBTRACTION RESOLVE_VARIANT MULTIPLY DIVIDE EQUALS
enum NavigationType NAVIGATE OVERLAY
enum TransitionType INSTANT_TRANSITION DISSOLVE SMART_ANIMATE
enum EasingType IN_CUBIC OUT_CUBIC
enum ConstraintType MIN CENTER MAX STRETCH SCALE
enum LeadingTrim NONE CAP_HEIGHT
enum NumberUnits RAW PIXELS PERCENT
struct GUID uint sessionID, uint localID
struct Color float r, float g, float b, float a
struct Vector float x, float y
struct Matrix float m00, float m01, float m02, float m10, float m11, float m12
struct ColorStop Color color, float position
message Image byte[] hash, string name, uint dataBlob
message AssetRef string key, string version
message VariableID GUID guid, AssetRef assetRef
message PropRefValue GUID defId
message AnyValue bool boolValue, float floatValue, VariableID alias, Color colorValue, PropRefValue propRefValue, TextData textDataValue, string textValue, Expression expressionValue
message Expression ExpressionFunction expressionFunction, VariableData[] expressionArguments
message VariableTarget VariableID id
message VariableSetID GUID guid, AssetRef assetRef
message ConditionalActions Action[] actions, VariableData condition
message VectorData uint vectorNetworkBlob, Vector normalizedSize, NodeChange[] styleOverrideTable
message ConnectorEndpoint GUID endpointNodeID, Vector position, Vector relativePosition, ConnectorMagnet magnet
message ConnectorControlPoint Vector position, Vector axis
message VariableData AnyValue value, DataType dataType
message Paint PaintType type, Color color, float opacity, bool visible, Image image, Matrix transform, ColorStop[] stops, VariableData colorVar, ImageScaleMode imageScaleMode
message ParentIndex GUID guid, string position
message Number float value, NumberUnits units
message FontName string family, string style, string postscript
message TextData string characters, uint[] characterStyleIDs, NodeChange[] styleOverrideTable
message Path WindingRule windingRule, uint commandsBlob
message GUIDPath GUID[] guids
message SymbolData GUID symbolID, NodeChange[] symbolOverrides, float uniformScaleFactor
message StyleId GUID guid, AssetRef assetRef
message PropValue bool boolValue, TextData textValue
message PropDef GUID id, string name, PropValue initialValue, PropType type, GUID parentPropDefId
message PropAssignment GUID defID, PropValue value
message MapEntry VariableData variableData, VariableField variableField
message VariableDataMap MapEntry[] entries
message SetMode GUID id, string name, string sortPosition
message ValuesEntry GUID modeID, VariableData variableData
message Values ValuesEntry[] entries
message ModeEntry VariableID variableSetID, GUID variableModeID
message ModeMap ModeEntry[] entries
message Event InteractionType interactionType
message Action GUID transitionNodeID, TransitionType transitionType, float transitionDuration, EasingType easingType, ConnectionType connectionType, NavigationType navigationType, VariableTarget targetVariable, VariableData targetVariableData, VariableSetID targetVariableSetID, GUID targetVariableModeID, ConditionalActions[] conditionalActions
message Interaction Event event, Action[] actions
message StartingPoint string name, string position
message NodeChange GUID guid, ParentIndex parentIndex, NodeType type, string name, bool visible, float opacity, Vector size, Matrix transform, Paint[] fillPaints, Paint[] strokePaints, float strokeWeight, float cornerRadius, bool resizeToFit, bool internalOnly, float fontSize, FontName fontName, TextData textData, uint styleID, Path[] fillGeometry, Path[] strokeGeometry, StyleType styleType, StyleId styleIdForFill, SymbolData symbolData, PropDef[] componentPropDefs, PropAssignment[] componentPropAssignments, VariableDataMap parameterConsumptionMap, SetMode[] variableSetModes, VariableID variableSetID, ResolvedType variableResolvedType, Values variableDataValues, ModeMap variableModeBySetMap, Interaction[] prototypeInteractions, StartingPoint prototypeStartingPoint, GUIDPath guidPath, StackMode stackMode, float stackSpacing, float stackHorizontalPadding, float stackVerticalPadding, uint count, float starInnerScale, VectorData vectorData, StrokeCap strokeCap, StrokeJoin strokeJoin, VectorMirror handleMirroring, ShapeWithTextType shapeWithTextType, ConnectorEndpoint connectorStart, ConnectorEndpoint connectorEnd, StrokeCap connectorStartCap, StrokeCap connectorEndCap, ConnectorLineStyle connectorLineStyle, ConstraintType horizontalConstraint, ConstraintType verticalConstraint, NodeChange[] derivedSymbolData, string key, string version, LeadingTrim leadingTrim, float[] dashPattern, ConnectorControlPoint[] connectorControlPoints, NodePhase phase, GUID overriddenSymbolID, Number lineHeight
message Blob byte[] bytes
message Message NodeChange[] nodeChanges, Blob[] blobs
";

fn schema() -> Schema {
    Schema::parse(SCHEMA).unwrap()
}

pub(super) fn o(fields: Vec<(&'static str, Kv<'static>)>) -> Kv<'static> {
    Kv::Object(fields)
}
fn f(x: f64) -> Kv<'static> {
    Kv::Float(x as f32)
}
fn u(x: u64) -> Kv<'static> {
    Kv::Uint(x)
}
fn e(n: &'static str) -> Kv<'static> {
    Kv::Enum(n)
}
pub(super) fn s(x: impl Into<String>) -> Kv<'static> {
    Kv::Str(x.into())
}
pub(super) fn g(l: u64) -> Kv<'static> {
    o(vec![("sessionID", u(1)), ("localID", u(l))])
}
pub(super) fn arr(v: Vec<Kv<'static>>) -> Kv<'static> {
    Kv::Array(v)
}
fn xy(x: f64, y: f64) -> Kv<'static> {
    o(vec![("x", f(x)), ("y", f(y))])
}
fn at(x: f64, y: f64) -> Kv<'static> {
    o(vec![("m00", f(1.0)), ("m01", f(0.0)), ("m02", f(x)), ("m10", f(0.0)), ("m11", f(1.0)), ("m12", f(y))])
}
fn rgb(r: f64, gr: f64, b: f64) -> Kv<'static> {
    o(vec![("r", f(r)), ("g", f(gr)), ("b", f(b)), ("a", f(1.0))])
}
pub(super) fn solid(r: f64, gr: f64, b: f64) -> Kv<'static> {
    o(vec![("type", e("SOLID")), ("color", rgb(r, gr, b)), ("opacity", f(1.0)), ("visible", Kv::Bool(true))])
}
fn root_guid() -> Kv<'static> {
    o(vec![("sessionID", u(0)), ("localID", u(0))])
}
fn alias_data(l: u64) -> Kv<'static> {
    o(vec![("value", o(vec![("alias", o(vec![("guid", g(l))]))])), ("dataType", e("ALIAS"))])
}
fn prop_ref(def: u64, field: &'static str) -> Kv<'static> {
    let data = o(vec![("value", o(vec![("propRefValue", o(vec![("defId", g(def))]))])), ("dataType", e("PROP_REF"))]);
    o(vec![("entries", arr(vec![o(vec![("variableData", data), ("variableField", e(field))])]))])
}

/// A node: id (0: the document), parent (id, position), type, name and further fields.
pub(super) fn node(id: u64, par: Option<(u64, &str)>, ty: &'static str, name: &str, mut more: Vec<(&'static str, Kv<'static>)>) -> Kv<'static> {
    let mut v = vec![("guid", if id == 0 { root_guid() } else { g(id) })];
    if let Some((p, pos)) = par {
        v.push(("parentIndex", o(vec![("guid", if p == 0 { root_guid() } else { g(p) }), ("position", s(pos))])));
    }
    v.push(("type", e(ty)));
    v.push(("name", s(name)));
    v.append(&mut more);
    o(v)
}

/// A path blob: a closed triangle.
fn triangle_blob() -> Vec<u8> {
    let mut b = Vec::new();
    for (cmd, pts) in [(1u8, vec![0.0f32, 0.0]), (2, vec![10.0, 0.0]), (2, vec![5.0, 8.0]), (0, vec![])] {
        b.push(cmd);
        for p in pts {
            b.extend_from_slice(&p.to_le_bytes());
        }
    }
    b
}

const HASH: [u8; 20] = [0xab; 20];

/// The fixture message: a page with a frame holding a rectangle (image fill, click interaction),
/// a two-style text, a group with a triangle vector and a star, a layer with a linked fill style,
/// one with a variable-bound fill, and an instance of a component with a boolean property
/// (property off, child renamed); a flow and an explicit variable mode; an unsupported sticky
/// note; styles and variables on the internal page.
fn message() -> Kv<'static> {
    let modes = arr(vec![
        o(vec![("id", g(90)), ("name", s("Light")), ("sortPosition", s("!"))]),
        o(vec![("id", g(91)), ("name", s("Dark")), ("sortPosition", s("\""))]),
    ]);
    let color_value = |c| o(vec![("value", o(vec![("colorValue", c)])), ("dataType", e("COLOR"))]);
    let values = o(vec![(
        "entries",
        arr(vec![
            o(vec![("modeID", g(90)), ("variableData", color_value(rgb(1.0, 1.0, 1.0)))]),
            o(vec![("modeID", g(91)), ("variableData", color_value(rgb(0.0, 0.0, 0.0)))]),
        ]),
    )]);
    let click = o(vec![
        ("event", o(vec![("interactionType", e("ON_CLICK"))])),
        (
            "actions",
            arr(vec![o(vec![
                ("transitionNodeID", g(20)),
                ("transitionType", e("SMART_ANIMATE")),
                ("transitionDuration", f(0.25)),
                ("easingType", e("OUT_CUBIC")),
                ("connectionType", e("INTERNAL_NODE")),
                ("navigationType", e("NAVIGATE")),
            ])]),
        ),
    ]);
    let font = |style: &str| o(vec![("family", s("Inter")), ("style", s(style)), ("postscript", s(""))]);
    let text = o(vec![
        ("characters", s("Hi there")),
        ("characterStyleIDs", arr(vec![u(0), u(0), u(0), u(5), u(5), u(5)])),
        ("styleOverrideTable", arr(vec![o(vec![("fontName", font("Bold")), ("styleID", u(5))])])),
    ]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(3, Some((2, "!")), "RECTANGLE", "Brand", vec![("styleType", e("FILL")), ("fillPaints", arr(vec![solid(0.0, 0.0, 1.0)]))]),
        node(4, Some((2, "\"")), "VARIABLE_SET", "Theme", vec![("variableSetModes", modes)]),
        node(
            5,
            Some((2, "#")),
            "VARIABLE",
            "surface",
            vec![("variableSetID", o(vec![("guid", g(4))])), ("variableResolvedType", e("COLOR")), ("variableDataValues", values)],
        ),
        // Listed before the frame, but its position puts it second.
        node(
            20,
            Some((1, "\"")),
            "SYMBOL",
            "Button",
            vec![
                ("size", xy(100.0, 40.0)),
                ("transform", at(500.0, 0.0)),
                ("fillPaints", arr(vec![solid(0.0, 1.0, 0.0)])),
                (
                    "componentPropDefs",
                    arr(vec![o(vec![
                        ("id", g(80)),
                        ("name", s("Show icon")),
                        ("initialValue", o(vec![("boolValue", Kv::Bool(true))])),
                        ("type", e("BOOL")),
                    ])]),
                ),
                ("stackMode", e("HORIZONTAL")),
                ("stackSpacing", f(8.0)),
                ("stackHorizontalPadding", f(12.0)),
                ("stackVerticalPadding", f(4.0)),
            ],
        ),
        node(
            21,
            Some((20, "!")),
            "ELLIPSE",
            "Icon",
            vec![("size", xy(16.0, 16.0)), ("transform", at(12.0, 12.0)), ("parameterConsumptionMap", prop_ref(80, "VISIBLE"))],
        ),
        node(
            10,
            Some((1, "!")),
            "FRAME",
            "Screen",
            vec![
                ("size", xy(400.0, 300.0)),
                ("fillPaints", arr(vec![solid(1.0, 1.0, 1.0)])),
                ("prototypeStartingPoint", o(vec![("name", s("Main flow")), ("position", s("!"))])),
                (
                    "variableModeBySetMap",
                    o(vec![("entries", arr(vec![o(vec![("variableSetID", o(vec![("guid", g(4))])), ("variableModeID", g(91))])]))]),
                ),
            ],
        ),
        node(
            11,
            Some((10, "!")),
            "ROUNDED_RECTANGLE",
            "Photo",
            vec![
                ("size", xy(50.0, 40.0)),
                ("transform", at(10.0, 20.0)),
                ("cornerRadius", f(6.0)),
                ("fillPaints", arr(vec![o(vec![("type", e("IMAGE")), ("image", o(vec![("hash", Kv::Bytes(HASH.to_vec()))]))])])),
                ("strokePaints", arr(vec![solid(0.0, 0.0, 0.0)])),
                ("strokeWeight", f(2.0)),
                ("prototypeInteractions", arr(vec![click])),
            ],
        ),
        node(
            12,
            Some((10, "\"")),
            "TEXT",
            "Title",
            vec![
                ("size", xy(120.0, 20.0)),
                ("transform", at(10.0, 80.0)),
                ("fillPaints", arr(vec![solid(0.0, 0.0, 0.0)])),
                ("fontSize", f(16.0)),
                ("fontName", font("Regular")),
                ("leadingTrim", e("CAP_HEIGHT")),
                ("textData", text),
            ],
        ),
        node(13, Some((10, "#")), "FRAME", "Group", vec![("size", xy(30.0, 30.0)), ("transform", at(100.0, 100.0)), ("resizeToFit", Kv::Bool(true))]),
        node(
            14,
            Some((13, "!")),
            "VECTOR",
            "Tri",
            vec![
                ("size", xy(10.0, 8.0)),
                ("transform", at(5.0, 6.0)),
                ("fillPaints", arr(vec![solid(1.0, 0.0, 0.0)])),
                ("fillGeometry", arr(vec![o(vec![("windingRule", e("NONZERO")), ("commandsBlob", u(0))])])),
            ],
        ),
        node(
            15,
            Some((13, "\"")),
            "STAR",
            "Star",
            vec![("size", xy(20.0, 20.0)), ("transform", at(10.0, 10.0)), ("count", u(6)), ("starInnerScale", f(0.5))],
        ),
        node(
            16,
            Some((10, "$")),
            "ROUNDED_RECTANGLE",
            "Styled",
            vec![
                ("size", xy(10.0, 10.0)),
                ("transform", at(0.0, 200.0)),
                // A stale copy of the style's paint: the style wins.
                ("fillPaints", arr(vec![solid(0.5, 0.5, 0.5)])),
                ("styleIdForFill", o(vec![("guid", g(3))])),
            ],
        ),
        node(
            17,
            Some((10, "%")),
            "ROUNDED_RECTANGLE",
            "Card",
            vec![
                ("size", xy(10.0, 10.0)),
                ("transform", at(20.0, 200.0)),
                ("fillPaints", arr(vec![o(vec![("type", e("SOLID")), ("color", rgb(0.0, 0.0, 0.0)), ("colorVar", alias_data(5))])])),
            ],
        ),
        node(
            18,
            Some((10, "&")),
            "INSTANCE",
            "Button copy",
            vec![
                ("size", xy(100.0, 40.0)),
                ("transform", at(200.0, 200.0)),
                ("fillPaints", arr(vec![solid(1.0, 0.0, 0.0)])),
                ("stackMode", e("HORIZONTAL")),
                (
                    "symbolData",
                    o(vec![
                        ("symbolID", g(20)),
                        ("symbolOverrides", arr(vec![o(vec![("guidPath", o(vec![("guids", arr(vec![g(21)]))])), ("name", s("Renamed icon"))])])),
                    ]),
                ),
                ("componentPropAssignments", arr(vec![o(vec![("defID", g(80)), ("value", o(vec![("boolValue", Kv::Bool(false))]))])])),
            ],
        ),
        node(19, Some((10, "'")), "STICKY", "Note", vec![]),
    ];
    o(vec![("nodeChanges", arr(nodes)), ("blobs", arr(vec![o(vec![("bytes", Kv::Bytes(triangle_blob()))])]))])
}

fn mapped(msg: &Kv) -> Mapped {
    to_rest(msg, "Fixture", &Options::default())
}

/// A node of the mapped document by name.
pub(super) fn named<'v>(json: &'v Value, name: &str) -> &'v Value {
    let mut pending = vec![&json["document"]];
    while let Some(n) = pending.pop() {
        if n["name"] == name {
            return n;
        }
        pending.extend(n["children"].as_array().into_iter().flatten());
    }
    panic!("no layer {name}")
}

#[test]
fn the_fixture_maps_onto_the_rest_shape() {
    let msg = message();
    let out = mapped(&msg);
    let json = &out.json;
    assert_eq!(json["name"], "Fixture");
    // The internal page is skipped; siblings by position.
    let pages = json["document"]["children"].as_array().unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!((pages[0]["type"].as_str(), pages[0]["name"].as_str()), (Some("CANVAS"), Some("Page A")));
    assert_eq!(pages[0]["children"][0]["name"], "Screen");
    let names: Vec<&str> = named(json, "Screen")["children"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Photo", "Title", "Group", "Styled", "Card", "Button copy", "Note"]);
    // An image fill names its image by the hash in hex; corner and stroke come along.
    let photo = named(json, "Photo");
    assert_eq!(photo["fills"][0]["type"], "IMAGE");
    assert_eq!(photo["fills"][0]["imageRef"], "ab".repeat(20));
    assert_eq!((photo["cornerRadius"].as_f64(), photo["strokeWeight"].as_f64()), (Some(6.0), Some(2.0)));
    assert_eq!(photo["interactions"][0]["actions"][0]["destinationId"], "1:20");
    // Text: the bold run over "the" is style 5.
    let title = named(json, "Title");
    assert_eq!(title["characters"], "Hi there");
    assert_eq!(title["style"]["fontSize"], 16.0);
    let runs: Vec<f64> = title["characterStyleOverrides"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!(runs, [0.0, 0.0, 0.0, 5.0, 5.0, 5.0]);
    assert_eq!(title["styleOverrideTable"]["5"]["fontStyle"], "Bold");
    // The vector's outline as SVG path data; the star's points and inner radius (extensions).
    let tri = named(json, "Tri");
    assert_eq!(tri["fillGeometry"][0]["path"], "M 0 0 L 10 0 L 5 8 Z");
    let star = named(json, "Star");
    assert_eq!((star["type"].as_str(), star["pointCount"].as_f64(), star["innerRadius"].as_f64()), (Some("STAR"), Some(6.0), Some(0.5)));
    // Shared style, variable binding, explicit mode.
    assert_eq!(named(json, "Styled")["styles"]["fill"], "1:3");
    assert_eq!(json["styles"]["1:3"]["name"], "Brand");
    assert_eq!(named(json, "Card")["fills"][0]["boundVariables"]["color"]["id"], "1:5");
    assert_eq!(named(json, "Screen")["explicitVariableModes"]["1:4"], "1:91");
    // A component, and an instance of it with its property off and its child renamed.
    assert_eq!(named(json, "Button")["type"], "COMPONENT");
    let inst = named(json, "Button copy");
    assert_eq!((inst["type"].as_str(), inst["componentId"].as_str()), (Some("INSTANCE"), Some("1:20")));
    assert_eq!(inst["children"][0]["name"], "Renamed icon");
    assert_eq!(inst["children"][0]["visible"], false);
    // A flow; the sticky note as a frame, with a warning.
    assert_eq!(pages[0]["flowStartingPoints"][0]["nodeId"], "1:10");
    assert_eq!(named(json, "Note")["type"], "FRAME");
    assert!(out.warnings.iter().any(|w| w.contains("sticky layers import as frames")), "{:?}", out.warnings);
}

#[test]
fn a_complete_board_sticky_maps_to_a_native_board_item() {
    let record = |id: u64, mut fields: Vec<(&'static str, Kv<'static>)>| {
        fields.push(("guidPath", o(vec![("guids", arr(vec![o(vec![("sessionID", u(40_000_000)), ("localID", u(id))])]))])));
        o(fields)
    };
    let background = record(0, vec![("fillPaints", arr(vec![solid(1.0, 0.75, 0.25)]))]);
    let note = record(
        1,
        vec![
            ("textData", o(vec![("characters", s("Board note"))])),
            ("fontSize", f(18.0)),
            ("fontName", o(vec![("family", s("Synthetic Sans")), ("style", s("Regular"))])),
            ("fillPaints", arr(vec![solid(0.0, 0.0, 0.0)])),
        ],
    );
    let bounds = |id, w, h, x, y| record(id, vec![("size", xy(w, h)), ("transform", at(x, y))]);
    let sticky = node(
        2,
        Some((1, "!")),
        "STICKY",
        "Sticky",
        vec![
            ("size", xy(240.0, 240.0)),
            ("nodeGenerationData", o(vec![("overrides", arr(vec![background, note]))])),
            (
                "derivedImmutableFrameData",
                o(vec![("version", u(1)), ("overrides", arr(vec![bounds(0, 240.0, 240.0, 0.0, 0.0), bounds(1, 200.0, 160.0, 20.0, 20.0)]))]),
            ),
        ],
    );
    let msg =
        o(vec![("nodeChanges", arr(vec![node(0, None, "DOCUMENT", "Doc", vec![]), node(1, Some((0, "!")), "CANVAS", "Page", vec![]), sticky]))]);
    let out = to_rest(&msg, "Board", &Options { board: true, ..Options::default() });
    let item = &out.json["document"]["children"][0]["children"][0];
    assert_eq!(item["board"]["type"], "sticky");
    assert_eq!(item["children"][0]["characters"], "Board note");
    assert!(!out.warnings.iter().any(|w| w.contains("sticky layers import as frames")), "{:?}", out.warnings);
}

#[test]
fn the_result_reads_as_the_typed_model() {
    let msg = message();
    let out = mapped(&msg);
    let file = File::from_value(out.json.clone(), 1000).unwrap();
    let document = file.document.as_ref().unwrap();
    assert_eq!(document.kind, Some(NodeType::Document));
    let tri = document.walk().find(|n| n.name.as_deref() == Some("Tri")).unwrap();
    assert_eq!(tri.kind, Some(NodeType::Vector));
    assert_eq!(tri.fill_geometry.as_ref().unwrap()[0].winding_rule.as_deref(), Some("NONZERO"));
    let star = document.walk().find(|n| n.name.as_deref() == Some("Star")).unwrap();
    assert_eq!(star.extra["pointCount"], 6.0);
    // Written back, the typed model holds the same file (whole numbers aside).
    let back = file.to_value().unwrap();
    assert_eq!(File::from_value(back, 1000).unwrap(), file);
}

#[test]
fn vector_networks_are_handed_over_beside_the_json() {
    // A vector with a network blob: three points, a closed region.
    let blob = crate::network::encode(&crate::network::Network {
        vertices: vec![
            crate::network::Vertex { style: 0, x: 0.0, y: 0.0 },
            crate::network::Vertex { style: 0, x: 1.0, y: 0.0 },
            crate::network::Vertex { style: 0, x: 0.5, y: 1.0 },
        ],
        segments: (0..3).map(|i| crate::network::Segment { style: 0, a: i, ta: (0.0, 0.0), b: (i + 1) % 3, tb: (0.0, 0.0) }).collect(),
        regions: vec![crate::network::Region { style: 0, non_zero: true, loops: vec![vec![0, 1, 2]] }],
    });
    let vd = o(vec![("vectorNetworkBlob", u(0)), ("normalizedSize", xy(1.0, 1.0))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "D", vec![]),
        node(1, Some((0, "!")), "CANVAS", "P", vec![]),
        node(2, Some((1, "!")), "VECTOR", "V", vec![("size", xy(20.0, 10.0)), ("vectorData", vd)]),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes)), ("blobs", arr(vec![o(vec![("bytes", Kv::Bytes(blob))])]))]);
    let out = mapped(&msg);
    assert_eq!(named(&out.json, "V")["vectorNetworkRef"], 0);
    let net = out.networks[0].as_ref().unwrap();
    // Scaled from the normalized size to the layer's.
    assert_eq!((net.vertices[1].x, net.vertices[2].y), (20.0, 10.0));
    assert_eq!(net.regions[0].loops, [vec![0, 1, 2]]);
    assert!(net.is_consistent());
}

/// Records the connector ends it is asked to route, and routes them straight.
#[derive(Default)]
struct Recording(RefCell<Vec<(RouteEnd, RouteEnd, Routing)>>);

impl Geometry for Recording {
    fn route(&self, from: RouteEnd, to: RouteEnd, routing: Routing, saved: Option<&SavedRuns>) -> Option<Vec<Point>> {
        self.0.borrow_mut().push((from, to, routing));
        Straight.route(from, to, routing, saved)
    }

    fn attach(&self, from: RouteEnd, to: RouteEnd) -> ((Point, Option<Side>), (Point, Option<Side>)) {
        Straight.attach(from, to)
    }
}

#[test]
fn connectors_are_routed_by_the_callers_geometry() {
    let end = |x: f64, y: f64| o(vec![("position", xy(x, y))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "D", vec![]),
        node(1, Some((0, "!")), "CANVAS", "P", vec![]),
        node(2, Some((1, "!")), "RECTANGLE", "Box", vec![("size", xy(40.0, 20.0)), ("transform", at(100.0, 100.0))]),
        node(
            3,
            Some((1, "\"")),
            "CONNECTOR",
            "Line",
            vec![
                ("connectorStart", end(10.0, 20.0)),
                ("connectorEnd", o(vec![("endpointNodeID", g(2)), ("magnet", e("LEFT"))])),
                ("connectorLineStyle", e("ELBOWED")),
            ],
        ),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    let geometry = Recording::default();
    let out = to_rest(&msg, "x", &Options { geometry: &geometry, ..Options::default() });
    let calls = geometry.0.borrow();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0],
        (RouteEnd::Point(Point::new(10.0, 20.0)), RouteEnd::Box(kurbo::Rect::new(100.0, 100.0, 140.0, 120.0), Side::Left), Routing::Elbow)
    );
    // The straight route the geometry gave: from the free end to the middle of the box's left side.
    let line = named(&out.json, "Line");
    assert_eq!(line["size"], json!({"x": 90.0, "y": 90.0}));
    assert_eq!(line["vectorNetwork"]["segments"].as_array().map(Vec::len), Some(1));
    assert!(out.warnings.iter().any(|w| w.contains("routed afresh")), "{:?}", out.warnings);
}

#[test]
fn the_outlined_stroke_note_is_read_only_under_the_key_given() {
    let plugin = o(vec![("pluginID", s("writer")), ("key", s("stroke")), ("value", s("{\"weight\":3}"))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "D", vec![]),
        node(1, Some((0, "!")), "CANVAS", "P", vec![]),
        node(2, Some((1, "!")), "RECTANGLE", "R", vec![("size", xy(4.0, 4.0)), ("pluginData", arr(vec![plugin]))]),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    assert!(named(&mapped(&msg).json, "R").get("outlinedStroke").is_none());
    let out = to_rest(&msg, "x", &Options { outlined_stroke: Some(("writer", "stroke")), ..Options::default() });
    assert_eq!(named(&out.json, "R")["outlinedStroke"], json!({"weight": 3}));
}

/// A colour variable whose Dark value is another variable at 10% (`COMPOSE_COLOR`), and one whose
/// Dark value is an arithmetic expression.
fn composed_colour_message() -> Kv<'static> {
    let modes = arr(vec![
        o(vec![("id", g(90)), ("name", s("Light")), ("sortPosition", s("!"))]),
        o(vec![("id", g(91)), ("name", s("Dark")), ("sortPosition", s("\""))]),
    ]);
    let expression = |function: &'static str, args: Vec<Kv<'static>>| {
        o(vec![
            ("value", o(vec![("expressionValue", o(vec![("expressionFunction", e(function)), ("expressionArguments", arr(args))]))])),
            ("dataType", e("EXPRESSION")),
        ])
    };
    let float = |x: f64| o(vec![("value", o(vec![("floatValue", f(x))])), ("dataType", e("FLOAT"))]);
    let values = |dark: Kv<'static>| {
        o(vec![(
            "entries",
            arr(vec![
                o(vec![("modeID", g(90)), ("variableData", alias_data(5))]),
                o(vec![("modeID", g(91)), ("variableData", dark)]),
            ]),
        )])
    };
    let colour = |id: u64, pos: &str, name: &str, values: Kv<'static>| {
        node(id, Some((2, pos)), "VARIABLE", name, vec![
            ("variableSetID", o(vec![("guid", g(4))])),
            ("variableResolvedType", e("COLOR")),
            ("variableDataValues", values),
        ])
    };
    let base = o(vec![(
        "entries",
        arr(vec![
            o(vec![("modeID", g(90)), ("variableData", o(vec![("value", o(vec![("colorValue", rgb(0.1, 0.2, 0.3))])), ("dataType", e("COLOR"))]))]),
            o(vec![("modeID", g(91)), ("variableData", o(vec![("value", o(vec![("colorValue", rgb(0.9, 0.8, 0.7))])), ("dataType", e("COLOR"))]))]),
        ]),
    )]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(4, Some((2, "!")), "VARIABLE_SET", "Theme", vec![("variableSetModes", modes)]),
        colour(5, "\"", "base", base),
        colour(6, "#", "border", values(expression("COMPOSE_COLOR", vec![alias_data(5), float(10.0)]))),
        colour(7, "$", "sum", values(expression("ADDITION", vec![float(1.0), float(2.0)]))),
    ];
    o(vec![("nodeChanges", arr(nodes))])
}

#[test]
fn a_composed_colour_value_keeps_its_source_and_opacity() {
    let msg = composed_colour_message();
    let json = mapped(&msg).json;
    let border = &json["meta"]["variables"]["1:6"]["valuesByMode"];
    assert_eq!(border["1:90"], json!({"type": "VARIABLE_ALIAS", "id": "1:5"}));
    assert_eq!(
        border["1:91"],
        json!({"type": "EXPRESSION", "value": {"expressionFunction": "COMPOSE_COLOR", "expressionArguments": [
            {"type": "ALIAS", "value": {"type": "VARIABLE_ALIAS", "id": "1:5"}},
            {"type": "FLOAT", "value": 10.0},
        ]}, "resolvedType": "COLOR"})
    );
    // Other expressions still have no value outside a prototype.
    let sum = &json["meta"]["variables"]["1:7"]["valuesByMode"];
    assert!(sum.get("1:91").is_none(), "{sum}");
}

/// A page with three rectangles filled by a paint of the given stored opacity: one bound to a
/// colour variable whose alpha is 0.5 in Light (the default mode) and 0.14 in Dark, and one
/// unbound.
fn bound_opacity_message(stored: f64) -> Kv<'static> {
    let modes = arr(vec![
        o(vec![("id", g(90)), ("name", s("Light")), ("sortPosition", s("!"))]),
        o(vec![("id", g(91)), ("name", s("Dark")), ("sortPosition", s("\""))]),
    ]);
    let tint = |a: f64| o(vec![("value", o(vec![("colorValue", o(vec![("r", f(0.1)), ("g", f(0.2)), ("b", f(0.3)), ("a", f(a))]))])), ("dataType", e("COLOR"))]);
    let values = o(vec![(
        "entries",
        arr(vec![
            o(vec![("modeID", g(90)), ("variableData", tint(0.5))]),
            o(vec![("modeID", g(91)), ("variableData", tint(0.14))]),
        ]),
    )]);
    let paint = |bound: bool| {
        let mut fields = vec![("type", e("SOLID")), ("color", rgb(0.1, 0.2, 0.3)), ("opacity", f(stored)), ("visible", Kv::Bool(true))];
        if bound {
            fields.push(("colorVar", alias_data(5)));
        }
        o(fields)
    };
    let rect = |id: u64, pos: &str, name: &str, bound: bool| {
        node(id, Some((1, pos)), "RECTANGLE", name, vec![("size", xy(4.0, 4.0)), ("fillPaints", arr(vec![paint(bound)]))])
    };
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(4, Some((2, "!")), "VARIABLE_SET", "Theme", vec![("variableSetModes", modes)]),
        node(5, Some((2, "\"")), "VARIABLE", "tint", vec![
            ("variableSetID", o(vec![("guid", g(4))])),
            ("variableResolvedType", e("COLOR")),
            ("variableDataValues", values),
        ]),
        rect(10, "!", "Bound", true),
        rect(11, "\"", "Unbound", false),
    ];
    o(vec![("nodeChanges", arr(nodes))])
}

#[test]
fn a_bound_paint_matching_a_mode_alpha_has_full_own_opacity() {
    let json = mapped(&bound_opacity_message(0.14)).json;
    assert_eq!(named(&json, "Bound")["fills"][0]["opacity"], json!(1.0));
    // An unbound paint keeps the opacity it stores.
    assert_eq!(named(&json, "Unbound")["fills"][0]["opacity"], json!(f64::from(0.14_f32)));
}

#[test]
fn a_bound_paint_matching_no_mode_alpha_divides_by_the_default_mode_alpha() {
    let json = mapped(&bound_opacity_message(0.25)).json;
    assert_eq!(named(&json, "Bound")["fills"][0]["opacity"], json!(0.5));
    assert_eq!(named(&json, "Unbound")["fills"][0]["opacity"], json!(0.25));
}

#[test]
fn a_linked_text_style_owns_case_and_decoration() {
    let text = |chars: &str| o(vec![("characters", s(chars))]);
    let link = |id: u64| o(vec![("guid", g(id))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(3, Some((2, "!")), "TEXT", "label", vec![("styleType", e("TEXT")), ("fontSize", f(12.0))]),
        node(4, Some((2, "\"")), "TEXT", "caps", vec![("styleType", e("TEXT")), ("fontSize", f(12.0)), ("textCase", e("UPPER"))]),
        // Copies left on the layer from before it took the style.
        node(10, Some((1, "!")), "TEXT", "Stale", vec![
            ("textData", text("Label")),
            ("styleIdForText", link(3)),
            ("textCase", e("UPPER")),
            ("textDecoration", e("STRIKETHROUGH")),
        ]),
        node(11, Some((1, "\"")), "TEXT", "Caps", vec![("textData", text("Label")), ("styleIdForText", link(4)), ("textCase", e("ORIGINAL"))]),
        node(12, Some((1, "#")), "TEXT", "Unstyled", vec![
            ("textData", text("Label")),
            ("textCase", e("UPPER")),
            ("textDecoration", e("UNDERLINE")),
        ]),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    let json = mapped(&msg).json;
    let typography = |name: &str| {
        let style = &named(&json, name)["style"];
        (style["textCase"].as_str().map(str::to_owned), style["textDecoration"].as_str().map(str::to_owned))
    };
    let pair = |c: &str, d: &str| (Some(c.to_owned()), Some(d.to_owned()));
    assert_eq!(typography("Stale"), pair("ORIGINAL", "NONE"));
    assert_eq!(typography("Caps"), pair("UPPER", "NONE"));
    assert_eq!(typography("Unstyled"), pair("UPPER", "UNDERLINE"));
}

#[test]
fn a_padding_the_file_leaves_out_is_zero() {
    let row = |id: u64, pos: &str, name: &str, padding: Vec<(&'static str, Kv<'static>)>| {
        let mut fields = vec![("size", xy(100.0, 40.0)), ("stackMode", e("HORIZONTAL"))];
        fields.extend(padding);
        node(id, Some((1, pos)), "FRAME", name, fields)
    };
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        // Zero paddings aren't written: only the top and left are set here.
        row(10, "!", "Top and left", vec![("stackVerticalPadding", f(8.0)), ("stackHorizontalPadding", f(12.0))]),
        row(11, "\"", "All four", vec![
            ("stackVerticalPadding", f(8.0)),
            ("stackHorizontalPadding", f(12.0)),
            ("stackPaddingBottom", f(4.0)),
            ("stackPaddingRight", f(6.0)),
        ]),
        row(12, "#", "Bottom and right", vec![("stackPaddingBottom", f(4.0)), ("stackPaddingRight", f(6.0))]),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    let json = mapped(&msg).json;
    let padding = |name: &str| {
        let n = named(&json, name);
        ["paddingTop", "paddingRight", "paddingBottom", "paddingLeft"].map(|k| n[k].as_f64().unwrap())
    };
    assert_eq!(padding("Top and left"), [8.0, 0.0, 0.0, 12.0]);
    assert_eq!(padding("All four"), [8.0, 6.0, 4.0, 12.0]);
    assert_eq!(padding("Bottom and right"), [0.0, 6.0, 4.0, 0.0]);
}

/// Everything a mapped value holds, as text (to look for ids anywhere in it).
fn holds(v: &Value, needle: &str) -> bool {
    v.to_string().contains(needle)
}

#[test]
fn mains_used_only_inside_slot_content_come_along() {
    let slot_def = o(vec![("id", g(70)), ("name", s("Content")), ("type", e("SLOT"))]);
    let slot_ref = {
        let data = o(vec![("value", o(vec![("propRefValue", o(vec![("defId", g(70))]))])), ("dataType", e("PROP_REF"))]);
        o(vec![("entries", arr(vec![o(vec![("variableData", data), ("variableField", e("SLOT_CONTENT_ID"))])]))])
    };
    let assign = o(vec![
        ("defID", g(70)),
        ("varValue", o(vec![("value", o(vec![("slotContentIdValue", o(vec![("guid", g(40))]))])), ("dataType", e("SLOT_CONTENT_ID"))])),
    ]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        // A library component the file keeps a copy of, used only inside the slot content below.
        node(30, Some((2, "!")), "SYMBOL", "Chip", vec![("size", xy(20.0, 20.0))]),
        node(31, Some((30, "!")), "RECTANGLE", "Chip body", vec![("size", xy(20.0, 20.0))]),
        node(40, Some((2, "\"")), "FRAME", "Sheet content", vec![("isSlotContent", Kv::Bool(true)), ("size", xy(100.0, 40.0))]),
        node(41, Some((40, "!")), "INSTANCE", "Chip", vec![("size", xy(20.0, 20.0)), ("symbolData", o(vec![("symbolID", g(30))]))]),
        node(20, Some((1, "!")), "SYMBOL", "Sheet", vec![("size", xy(100.0, 40.0)), ("componentPropDefs", arr(vec![slot_def]))]),
        node(21, Some((20, "!")), "FRAME", "Content", vec![("size", xy(100.0, 40.0)), ("parameterConsumptionMap", slot_ref)]),
        node(10, Some((1, "\"")), "INSTANCE", "Sheet", vec![
            ("size", xy(100.0, 40.0)),
            ("symbolData", o(vec![("symbolID", g(20))])),
            ("componentPropAssignments", arr(vec![assign])),
        ]),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    let out = mapped(&msg);
    let json = &out.json;
    let chip = named(json, "Chip");
    assert_eq!(chip["componentId"], "1:30", "{chip}");
    // The copy of the main the slot's instance names is mapped with the file.
    assert!(holds(&json[FIG_LIBRARY_CONTEXTS_FIELD], "\"1:30\""), "{}", json[FIG_LIBRARY_CONTEXTS_FIELD]);
}

#[test]
fn no_variable_table_outlives_the_mapping() {
    let msg = message();
    let _ = mapped(&msg);
    assert!(!VarCanon::installed());
}

#[test]
fn the_layer_cap_holds() {
    let mut nodes = vec![node(0, None, "DOCUMENT", "D", vec![]), node(1, Some((0, "!")), "CANVAS", "P", vec![])];
    nodes.extend((2..12).map(|i| node(i, Some((1, "!")), "RECTANGLE", "R", vec![("size", xy(1.0, 1.0))])));
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    let out = to_rest(&msg, "x", &Options { max_nodes: 5, ..Options::default() });
    assert!(out.warnings.iter().any(|w| w.contains("more than 5 layers")), "{:?}", out.warnings);
    assert!(!mapped(&msg).warnings.iter().any(|w| w.contains("more than")));
    // The budget follows the compressed canvas, between its floor and ceiling.
    assert_eq!(layer_budget(0), MAX_NODES);
    assert!(layer_budget(83_491_232) > 894_004);
    assert_eq!(layer_budget(usize::MAX), MAX_FIG_NODES);
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

#[test]
fn mangled_messages_never_panic() {
    let sc = schema();
    let root = sc.find("Message").unwrap();
    let bytes = encode::message(&sc, root, &message()).unwrap();
    let mut r = Lcg(11);
    for cut in (0..bytes.len()).step_by(3) {
        if let Ok(kv) = sc.decode_message(root, &bytes[..cut]) {
            let _ = mapped(&kv);
        }
    }
    for _ in 0..1500 {
        let mut m = bytes.clone();
        for _ in 0..1 + r.next() % 4 {
            let i = (r.next() as usize) % m.len();
            m[i] = r.next() as u8;
        }
        if let Ok(kv) = sc.decode_message(root, &m) {
            let out = mapped(&kv);
            assert!(craft_figma_rest::check(&out.json, usize::MAX).is_ok());
        }
    }
}

/// The GUID written for "none".
fn empty_guid() -> Kv<'static> {
    o(vec![("sessionID", u(4_294_967_295)), ("localID", u(4_294_967_295))])
}

fn symbol(main: u64, overrides: Vec<Kv<'static>>) -> Kv<'static> {
    o(vec![("symbolID", g(main)), ("symbolOverrides", arr(overrides))])
}

fn row(path: &[u64], more: Vec<(&'static str, Kv<'static>)>) -> Kv<'static> {
    let mut fields = vec![("guidPath", o(vec![("guids", arr(path.iter().map(|id| g(*id)).collect()))]))];
    fields.extend(more);
    o(fields)
}

/// A Badge main with a label, an Error variant, a Card main holding a Badge instance whose
/// `overriddenSymbolID` is the empty GUID and a second one the Card swaps to Error, and a Card
/// instance whose override rows write the empty GUID over both.
fn cards() -> Mapped {
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let msg = o(vec![(
        "nodeChanges",
        arr(vec![
            node(1, None, "DOCUMENT", "Document", vec![]),
            n(2, 1, "CANVAS", "Page", vec![]),
            n(10, 2, "SYMBOL", "Property 1=Informative", vec![]),
            n(11, 10, "RECTANGLE", "Label", vec![]),
            n(20, 2, "SYMBOL", "Property 1=Error", vec![]),
            n(21, 20, "RECTANGLE", "Error label", vec![]),
            n(30, 2, "SYMBOL", "Card", vec![]),
            n(31, 30, "INSTANCE", "Badge", vec![("symbolData", symbol(10, vec![])), ("overriddenSymbolID", empty_guid())]),
            n(32, 30, "INSTANCE", "Swapped badge", vec![("symbolData", symbol(10, vec![])), ("overriddenSymbolID", g(20))]),
            n(
                40,
                2,
                "INSTANCE",
                "Card copy",
                vec![(
                    "symbolData",
                    symbol(30, vec![row(&[31], vec![("overriddenSymbolID", empty_guid())]), row(&[32], vec![("overriddenSymbolID", empty_guid())])]),
                )],
            ),
        ]),
    )]);
    mapped(&msg)
}

/// The main of the `index`th child of `card`.
fn badge_main(json: &Value, card: &str, index: usize) -> Option<String> {
    let badge = &named(json, card)["children"][index];
    (badge["type"] == "INSTANCE").then(|| badge["componentId"].as_str().map(str::to_string)).flatten()
}

#[test]
fn an_empty_swap_guid_keeps_the_instance_of_its_main() {
    let out = cards();
    assert!(out.warnings.is_empty(), "no missing components: {:?}", out.warnings);
    for card in ["Card", "Card copy"] {
        assert_eq!(badge_main(&out.json, card, 0).as_deref(), Some("1:10"), "{card}");
        assert_eq!(named(&out.json, card)["children"][0]["children"][0]["name"], "Label", "{card}: the main's layers");
    }
}

#[test]
fn an_empty_swap_guid_on_a_row_resets_a_swap_below_it_to_the_default_main() {
    let out = cards();
    // In the Card main the badge is swapped to Error; the Card instance's row writes the empty
    // GUID over that swap: back to the main its symbolData names.
    assert_eq!(badge_main(&out.json, "Card", 1).as_deref(), Some("1:20"));
    assert_eq!(badge_main(&out.json, "Card copy", 1).as_deref(), Some("1:10"));
}

/// A three-point network blob whose points have no style of their own.
fn triangle_network() -> Vec<u8> {
    crate::network::encode(&crate::network::Network {
        vertices: vec![
            crate::network::Vertex { style: 0, x: 0.0, y: 0.0 },
            crate::network::Vertex { style: 0, x: 1.0, y: 0.0 },
            crate::network::Vertex { style: 0, x: 0.5, y: 1.0 },
        ],
        segments: (0..3).map(|i| crate::network::Segment { style: 0, a: i, ta: (0.0, 0.0), b: (i + 1) % 3, tb: (0.0, 0.0) }).collect(),
        regions: vec![crate::network::Region { style: 0, non_zero: true, loops: vec![vec![0, 1, 2]] }],
    })
}

#[test]
fn points_without_a_radius_of_their_own_take_the_layers() {
    let vd = || o(vec![("vectorNetworkBlob", u(0)), ("normalizedSize", xy(1.0, 1.0))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "D", vec![]),
        node(1, Some((0, "!")), "CANVAS", "P", vec![]),
        node(2, Some((1, "!")), "SYMBOL", "Main", vec![("size", xy(20.0, 20.0))]),
        node(3, Some((2, "!")), "VECTOR", "V", vec![("size", xy(20.0, 20.0)), ("vectorData", vd()), ("cornerRadius", f(4.0))]),
        // An instance overriding the vector's radius: its own network, not its main's.
        node(
            4,
            Some((1, "\"")),
            "INSTANCE",
            "I",
            vec![
                ("size", xy(20.0, 20.0)),
                (
                    "symbolData",
                    o(vec![
                        ("symbolID", g(2)),
                        ("symbolOverrides", arr(vec![o(vec![("guidPath", o(vec![("guids", arr(vec![g(3)]))])), ("cornerRadius", f(7.0))])])),
                    ]),
                ),
            ],
        ),
    ];
    let msg = o(vec![("nodeChanges", arr(nodes)), ("blobs", arr(vec![o(vec![("bytes", Kv::Bytes(triangle_network()))])]))]);
    let out = mapped(&msg);
    let radii = |r: &Value| -> Vec<f64> {
        let net = out.networks[r.as_u64().unwrap() as usize].as_ref().unwrap();
        net.vertices.iter().map(|v| v.radius).collect()
    };
    assert_eq!(radii(&named(&out.json, "Main")["children"][0]["vectorNetworkRef"]), [4.0, 4.0, 4.0]);
    let in_instance = &named(&out.json, "I")["children"][0];
    assert_eq!(radii(&in_instance["vectorNetworkRef"]), [7.0, 7.0, 7.0]);
}

/// 270 frames inside one another, or 270 mains each holding an instance of the next: past the
/// nesting limit either way.
fn nested(instances: bool) -> Kv<'static> {
    let mut nodes = vec![node(0, None, "DOCUMENT", "D", vec![]), node(1, Some((0, "!")), "CANVAS", "P", vec![])];
    let levels = 270;
    if instances {
        // Index every main, but map only a long and a short chain plus the top instance.
        for i in 0..levels {
            let id = 10 + 2 * i;
            nodes.push(node(id, (i == 0 || i + 2 == levels).then_some((1, "!")), "SYMBOL", "M", vec![("size", xy(1.0, 1.0))]));
            if i + 1 < levels {
                nodes.push(node(
                    id + 1,
                    Some((id, "!")),
                    "INSTANCE",
                    "I",
                    vec![("size", xy(1.0, 1.0)), ("symbolData", o(vec![("symbolID", g(id + 2))]))],
                ));
            }
        }
        nodes.push(node(5, Some((1, "\"")), "INSTANCE", "Top", vec![("size", xy(1.0, 1.0)), ("symbolData", o(vec![("symbolID", g(10))]))]));
    } else {
        let mut parent = 1;
        for i in 0..levels {
            nodes.push(node(10 + i, Some((parent, "!")), "FRAME", "F", vec![("size", xy(1.0, 1.0))]));
            parent = 10 + i;
        }
    }
    o(vec![("nodeChanges", arr(nodes))])
}

#[test]
fn deep_nesting_stops_at_the_limit_within_a_small_stack() {
    // The walk recurses once per level, in small frames: past the limit of 256 it fits the 1 MiB
    // stack of a WebAssembly build (an unoptimised build maps it on 512 KiB).
    let run = || {
        for instances in [false, true] {
            let msg = nested(instances);
            let out = mapped(&msg);
            assert!(
                out.warnings.iter().any(|w| w.starts_with(&format!("layers nested deeper than {MAX_DEPTH} levels were skipped"))),
                "{:?}",
                out.warnings
            );
            assert!(craft_figma_rest::check(&out.json, usize::MAX).is_ok());
        }
    };
    std::thread::Builder::new().stack_size(1 << 20).spawn(run).unwrap().join().unwrap();
}

/// Checked live: an override row of an instance scaled with the Scale tool is in its main's space
/// (an override stroke weight of 4 draws at 3 under a factor of 0.75); derived rows are at the
/// instance's scale already.
#[test]
fn a_scaled_instances_override_rows_take_its_factor() {
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let scaled = o(vec![
        ("symbolID", g(10)),
        ("symbolOverrides", arr(vec![row(&[11], vec![("strokeWeight", f(4.0))])])),
        ("uniformScaleFactor", f(0.75)),
    ]);
    let msg = o(vec![(
        "nodeChanges",
        arr(vec![
            node(1, None, "DOCUMENT", "Document", vec![]),
            n(2, 1, "CANVAS", "Page", vec![]),
            n(10, 2, "SYMBOL", "Icon", vec![("size", xy(24.0, 24.0))]),
            n(11, 10, "ROUNDED_RECTANGLE", "Mark", vec![("size", xy(24.0, 24.0)), ("strokeWeight", f(2.0))]),
            n(20, 2, "INSTANCE", "Small icon", vec![("size", xy(18.0, 18.0)), ("symbolData", scaled)]),
        ]),
    )]);
    let json = mapped(&msg).json;
    let mark = &named(&json, "Small icon")["children"][0];
    assert_eq!(mark["strokeWeight"].as_f64(), Some(3.0), "{mark}");
}

/// Rows an outer instance writes into a scaled instance nested in its main are in that nested
/// main's space too, so they take the nested factor (checked on a real file: a row size of
/// 42.667 draws at 32 and a stroke weight of 4 at 3 under a nested factor of 0.75); the derived
/// rows stay as they are.
#[test]
fn an_outer_instances_rows_take_the_factor_of_the_scaled_instance_they_address() {
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let nested = o(vec![("symbolID", g(20)), ("uniformScaleFactor", f(0.75))]);
    let outer = o(vec![
        ("symbolID", g(10)),
        ("symbolOverrides", arr(vec![row(&[12], vec![("size", xy(42.0, 42.0))]), row(&[12, 21], vec![("strokeWeight", f(4.0))])])),
    ]);
    let msg = o(vec![(
        "nodeChanges",
        arr(vec![
            node(1, None, "DOCUMENT", "Document", vec![]),
            n(2, 1, "CANVAS", "Page", vec![]),
            n(20, 2, "SYMBOL", "Icon", vec![("size", xy(24.0, 24.0))]),
            n(21, 20, "ROUNDED_RECTANGLE", "Mark", vec![("size", xy(24.0, 24.0)), ("strokeWeight", f(2.0))]),
            n(10, 2, "SYMBOL", "Button", vec![("size", xy(60.0, 60.0))]),
            n(12, 10, "INSTANCE", "Icon slot", vec![("size", xy(18.0, 18.0)), ("symbolData", nested)]),
            n(30, 2, "INSTANCE", "Button copy", vec![("size", xy(60.0, 60.0)), ("symbolData", outer)]),
        ]),
    )]);
    let json = mapped(&msg).json;
    let slot = &named(&json, "Button copy")["children"][0];
    assert_eq!(slot["size"]["x"].as_f64(), Some(31.5), "{slot}");
    assert_eq!(slot["children"][0]["strokeWeight"].as_f64(), Some(3.0), "{slot}");
}

/// A library copy of a collection keeps its mode ids: Figma applies a mode chosen for one to the
/// other (checked against the paints Figma caches on plain layers: a frame set to Light on a local
/// collection shows its library copy's variables in Light).
#[test]
fn a_mode_chosen_for_a_collection_holds_for_its_library_copy() {
    let modes = || {
        arr(vec![
            o(vec![("id", g(90)), ("name", s("Dark")), ("sortPosition", s("!"))]),
            o(vec![("id", g(91)), ("name", s("Light")), ("sortPosition", s("\""))]),
        ])
    };
    let mode_map = o(vec![(
        "entries",
        arr(vec![o(vec![("variableSetID", o(vec![("guid", g(4))])), ("variableModeID", g(91))])]),
    )]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(4, Some((2, "!")), "VARIABLE_SET", "Semantic", vec![("variableSetModes", modes())]),
        node(8, Some((2, "\"")), "VARIABLE_SET", "Semantic", vec![("variableSetModes", modes()), ("key", s("lib-semantic")), ("version", s("1:1"))]),
        node(10, Some((1, "!")), "FRAME", "Light screen", vec![("size", xy(100.0, 100.0)), ("variableModeBySetMap", mode_map)]),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let screen = named(&json, "Light screen");
    assert_eq!(screen["explicitVariableModes"], json!({"1:4": "1:91", "1:8": "1:91"}), "{screen}");
}

/// A main component's own root modes win over an instance's for the same collection (checked
/// live): a nested instance whose main was swapped keeps no stale mode copied from the old main,
/// and a collection the main's root doesn't set keeps the instance's mode.
#[test]
fn a_swapped_instances_modes_follow_its_new_mains_root() {
    let set_modes = || {
        arr(vec![
            o(vec![("id", g(90)), ("name", s("A")), ("sortPosition", s("!"))]),
            o(vec![("id", g(91)), ("name", s("B")), ("sortPosition", s("\""))]),
        ])
    };
    let mode_map = |pairs: &[(u64, u64)]| {
        o(vec![(
            "entries",
            arr(pairs.iter().map(|&(set, mode)| o(vec![("variableSetID", o(vec![("guid", g(set))])), ("variableModeID", g(mode))])).collect()),
        )])
    };
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        n(1, 0, "CANVAS", "Page", vec![]),
        n(2, 0, "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        n(4, 2, "VARIABLE_SET", "Tone", vec![("variableSetModes", set_modes())]),
        n(5, 2, "VARIABLE_SET", "Size", vec![("variableSetModes", arr(vec![o(vec![("id", g(70)), ("name", s("S")), ("sortPosition", s("!"))])]))]),
        // Old and new mains: the new one's root sets Tone only.
        n(20, 1, "SYMBOL", "Old", vec![("size", xy(10.0, 10.0)), ("variableModeBySetMap", mode_map(&[(4, 90)]))]),
        n(21, 1, "SYMBOL", "New", vec![("size", xy(10.0, 10.0)), ("variableModeBySetMap", mode_map(&[(4, 91)]))]),
        n(10, 1, "SYMBOL", "Host", vec![("size", xy(10.0, 10.0))]),
        n(
            12,
            10,
            "INSTANCE",
            "Nested",
            vec![
                ("size", xy(10.0, 10.0)),
                ("symbolData", o(vec![("symbolID", g(20))])),
                ("overriddenSymbolID", g(21)),
                ("variableModeBySetMap", mode_map(&[(4, 90), (5, 70)])),
            ],
        ),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let nested = &named(&json, "Host")["children"][0];
    assert_eq!(nested["componentId"], "1:21", "{nested}");
    assert_eq!(nested["explicitVariableModes"]["1:4"], "1:91", "{nested}");
    assert_eq!(nested["explicitVariableModes"]["1:5"], "1:70", "{nested}");
}

/// An instance that was not swapped keeps its own mode over its main's root (checked live).
#[test]
fn an_unswapped_instance_keeps_its_own_mode_over_its_mains() {
    let set_modes = || {
        arr(vec![
            o(vec![("id", g(90)), ("name", s("A")), ("sortPosition", s("!"))]),
            o(vec![("id", g(91)), ("name", s("B")), ("sortPosition", s("\""))]),
        ])
    };
    let mode_map = |mode: u64| {
        o(vec![("entries", arr(vec![o(vec![("variableSetID", o(vec![("guid", g(4))])), ("variableModeID", g(mode))])]))])
    };
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        n(1, 0, "CANVAS", "Page", vec![]),
        n(2, 0, "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        n(4, 2, "VARIABLE_SET", "Tone", vec![("variableSetModes", set_modes())]),
        n(20, 1, "SYMBOL", "Main", vec![("size", xy(10.0, 10.0)), ("variableModeBySetMap", mode_map(91))]),
        n(
            12,
            1,
            "INSTANCE",
            "Copy",
            vec![("size", xy(10.0, 10.0)), ("symbolData", o(vec![("symbolID", g(20))])), ("variableModeBySetMap", mode_map(90))],
        ),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let copy = named(&json, "Copy");
    assert_eq!(copy["explicitVariableModes"]["1:4"], "1:90", "{copy}");
}

/// A linked paint style owns the layer's paints and their variable bindings: a stale node-level
/// bound fill (or stroke) with another variable gives way to the style's own (checked live).
#[test]
fn a_linked_style_beats_a_stale_bound_paint() {
    let bound = |r: f64, var: u64| o(vec![("type", e("SOLID")), ("color", rgb(r, 0.0, 0.0)), ("opacity", f(1.0)), ("colorVar", alias_data(var))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(3, Some((2, "!")), "RECTANGLE", "Black", vec![("styleType", e("FILL")), ("fillPaints", arr(vec![bound(0.0, 6)]))]),
        node(
            10,
            Some((1, "!")),
            "ROUNDED_RECTANGLE",
            "Linked",
            vec![
                ("size", xy(10.0, 10.0)),
                ("fillPaints", arr(vec![bound(1.0, 7)])),
                ("styleIdForFill", o(vec![("guid", g(3))])),
                ("strokePaints", arr(vec![bound(1.0, 7)])),
                ("styleIdForStrokeFill", o(vec![("guid", g(3))])),
            ],
        ),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let layer = named(&json, "Linked");
    for k in ["fills", "strokes"] {
        assert_eq!(layer[k][0]["color"]["r"].as_f64(), Some(0.0), "{k} {layer}");
        assert_eq!(layer[k][0]["boundVariables"]["color"]["id"], "1:6", "{k} {layer}");
    }
    assert_eq!(layer["styles"]["fill"], "1:3", "{layer}");
    assert_eq!(layer["styles"]["stroke"], "1:3", "{layer}");
}

/// A linked style whose paints bind nothing does not take over the layer's bindings: the node-level
/// bound fill keeps its variable (the exception in `look`).
#[test]
fn a_bound_fill_under_a_style_that_binds_nothing_keeps_its_binding() {
    let bound = |r: f64, var: u64| o(vec![("type", e("SOLID")), ("color", rgb(r, 0.0, 0.0)), ("opacity", f(1.0)), ("colorVar", alias_data(var))]);
    let plain = |r: f64| o(vec![("type", e("SOLID")), ("color", rgb(r, 0.0, 0.0)), ("opacity", f(1.0))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(3, Some((2, "!")), "RECTANGLE", "Plain", vec![("styleType", e("FILL")), ("fillPaints", arr(vec![plain(0.0)]))]),
        node(
            10,
            Some((1, "!")),
            "ROUNDED_RECTANGLE",
            "Linked",
            vec![
                ("size", xy(10.0, 10.0)),
                ("fillPaints", arr(vec![bound(1.0, 7)])),
                ("styleIdForFill", o(vec![("guid", g(3))])),
            ],
        ),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let layer = named(&json, "Linked");
    assert_eq!(layer["fills"][0]["boundVariables"]["color"]["id"], "1:7", "{layer}");
}

/// Library copies share a mode signature only a few at a time: a signature held by more sets than
/// that is not copies of one collection, and spreading a mode over all of them would write one
/// entry per set on every layer that chooses a mode.
#[test]
fn a_mode_signature_held_by_many_sets_does_not_spread() {
    let modes = || arr(vec![o(vec![("id", g(90)), ("name", s("Only")), ("sortPosition", s("!"))])]);
    let mode_map = o(vec![(
        "entries",
        arr(vec![o(vec![("variableSetID", o(vec![("guid", g(4))])), ("variableModeID", g(90))])]),
    )]);
    let mut nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(4, Some((2, "!")), "VARIABLE_SET", "Set", vec![("variableSetModes", modes())]),
        node(10, Some((1, "!")), "FRAME", "Screen", vec![("size", xy(100.0, 100.0)), ("variableModeBySetMap", mode_map)]),
    ];
    for i in 0..40u64 {
        let key: &'static str = Box::leak(format!("lib-{i}").into_boxed_str());
        nodes.push(node(100 + i, Some((2, "\"")), "VARIABLE_SET", "Set", vec![("variableSetModes", modes()), ("key", s(key)), ("version", s("1:1"))]));
    }
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let screen = named(&json, "Screen");
    assert_eq!(screen["explicitVariableModes"], json!({"1:4": "1:90"}), "{screen}");
}

/// A glass effect keeps its look: the file's specular, refraction and chromatic aberration fields
/// are the REST light, refraction, depth and dispersion (checked against the Plugin API on a
/// real style: specularAngle 315 / specularIntensity 0.7 / refractionIntensity 0 /
/// refractionRadius 20 / chromaticAberration 0.2 read as lightAngle 315, lightIntensity 0.7,
/// refraction 0, depth 20, dispersion 0.2).
#[test]
fn a_glass_effect_keeps_its_light_refraction_depth_and_dispersion() {
    let glass = o(vec![
        ("type", e("GLASS")),
        ("radius", f(15.0)),
        ("visible", Kv::Bool(true)),
        ("specularAngle", f(315.0)),
        ("specularIntensity", f(0.7)),
        ("refractionIntensity", f(0.25)),
        ("refractionRadius", f(20.0)),
        ("chromaticAberration", f(0.2)),
    ]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(10, Some((1, "!")), "FRAME", "Glass", vec![("size", xy(100.0, 100.0)), ("effects", arr(vec![glass]))]),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let fx = &named(&json, "Glass")["effects"][0];
    for (key, want) in [("lightAngle", 315.0), ("lightIntensity", 0.7), ("refraction", 0.25), ("depth", 20.0), ("dispersion", 0.2), ("radius", 15.0)] {
        assert!(fx[key].as_f64().is_some_and(|v| (v - want).abs() < 1e-6), "{key}: {fx}");
    }
}

/// A grid's gaps are its row and column gaps: a stack spacing variable still bound on it (from
/// before it became a grid) draws nothing in Figma, so it isn't bound to the gap.
#[test]
fn a_grid_drops_a_stack_spacing_binding() {
    let consumption = o(vec![(
        "entries",
        arr(vec![o(vec![("variableData", alias_data(5)), ("variableField", e("STACK_SPACING"))])]),
    )]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(10, Some((1, "!")), "FRAME", "Grid", vec![("size", xy(100.0, 100.0)), ("stackMode", e("GRID")), ("variableConsumptionMap", consumption.clone())]),
        node(11, Some((1, "\"")), "FRAME", "Row", vec![("size", xy(100.0, 100.0)), ("stackMode", e("HORIZONTAL")), ("variableConsumptionMap", consumption)]),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    assert!(named(&json, "Grid").get("boundVariables").and_then(|b| b.get("itemSpacing")).is_none(), "{}", named(&json, "Grid"));
    assert!(named(&json, "Row")["boundVariables"].get("itemSpacing").is_some(), "{}", named(&json, "Row"));
}

/// A text property value.
fn text_value(t: &'static str) -> Kv<'static> {
    o(vec![("textValue", o(vec![("characters", s(t))]))])
}

fn text_assignment(def: u64, t: &'static str) -> Kv<'static> {
    o(vec![("defID", g(def)), ("value", text_value(t))])
}

/// A variant of a set: owns copy `copy` of the set's property `def`, and shows it in a text layer.
fn variant(id: u64, set: u64, def: u64, copy: u64, shown: &'static str, more: Vec<Kv<'static>>) -> Vec<Kv<'static>> {
    let copies = arr(vec![o(vec![("id", g(copy)), ("parentPropDefId", g(def))])]);
    let mut kids = vec![node(id + 100, Some((id, "!")), "TEXT", "Text", vec![
        ("textData", o(vec![("characters", s(shown))])),
        ("parameterConsumptionMap", prop_ref(copy, "TEXT_DATA")),
    ])];
    kids.extend(more);
    let mut nodes = vec![node(id, Some((set, "!")), "SYMBOL", "Variant", vec![("componentPropDefs", copies)])];
    nodes.extend(kids);
    nodes
}

/// A set `set` with a TEXT property `def`, and two variants that each own a copy of it.
fn label_set(set: u64, def: u64, a: (u64, u64), b: (u64, u64), shown: (&'static str, &'static str), more: Vec<Kv<'static>>) -> Vec<Kv<'static>> {
    let defs = arr(vec![o(vec![("id", g(def)), ("name", s("Label")), ("type", e("TEXT")), ("initialValue", text_value("default"))])]);
    let mut nodes = vec![node(set, Some((1, "!")), "FRAME", "Set", vec![("componentPropDefs", defs)])];
    nodes.extend(variant(a.0, set, def, a.1, shown.0, more));
    nodes.extend(variant(b.0, set, def, b.1, shown.1, vec![]));
    nodes
}

fn shown_text(json: &Value, instance: &str) -> String {
    named(json, instance)["children"][0]["characters"].as_str().unwrap_or_default().to_owned()
}

fn instance_of(id: u64, name: &str, main: u64, assignments: Vec<Kv<'static>>) -> Kv<'static> {
    node(id, Some((1, "\"")), "INSTANCE", name, vec![
        ("symbolData", o(vec![("symbolID", g(main))])),
        ("componentPropAssignments", arr(assignments)),
    ])
}

fn label_doc(assignments: Vec<Kv<'static>>) -> Value {
    let mut nodes = vec![node(0, None, "DOCUMENT", "Document", vec![]), node(1, Some((0, "!")), "CANVAS", "Page A", vec![])];
    nodes.extend(label_set(20, 70, (21, 71), (22, 72), ("A main", "B main"), vec![]));
    nodes.push(instance_of(30, "Inst", 21, assignments));
    mapped(&o(vec![("nodeChanges", arr(nodes))])).json
}

#[test]
fn an_assignment_to_a_sibling_variants_copy_of_a_property_is_ignored() {
    let json = label_doc(vec![text_assignment(72, "sibling")]);
    assert_eq!(shown_text(&json, "Inst"), "A main");
}

#[test]
fn only_the_copy_the_current_variant_owns_applies() {
    let json = label_doc(vec![text_assignment(71, "mine"), text_assignment(72, "sibling")]);
    assert_eq!(shown_text(&json, "Inst"), "mine");
    let json = label_doc(vec![text_assignment(72, "sibling"), text_assignment(71, "mine")]);
    assert_eq!(shown_text(&json, "Inst"), "mine");
}

#[test]
fn a_nested_layers_own_assignment_survives_an_outer_row_assigning_a_siblings_copy() {
    // The outer main holds a nested instance of variant 41, which assigns its own copy 81.
    let nested = node(25, Some((21, "\"")), "INSTANCE", "Nested", vec![
        ("symbolData", o(vec![("symbolID", g(41))])),
        ("componentPropAssignments", arr(vec![text_assignment(81, "Print")])),
    ]);
    let mut nodes = vec![node(0, None, "DOCUMENT", "Document", vec![]), node(1, Some((0, "!")), "CANVAS", "Page A", vec![])];
    nodes.extend(label_set(20, 70, (21, 71), (22, 72), ("A main", "B main"), vec![nested]));
    nodes.extend(label_set(40, 80, (41, 81), (42, 82), ("Button", "Disabled"), vec![]));
    // The outer instance's row for the nested one assigns only the other variant's copy.
    let row = o(vec![("guidPath", o(vec![("guids", arr(vec![g(25)]))])), ("componentPropAssignments", arr(vec![text_assignment(82, "Other")]))]);
    nodes.push(node(30, Some((1, "\"")), "INSTANCE", "Inst", vec![("symbolData", o(vec![("symbolID", g(21)), ("symbolOverrides", arr(vec![row]))]))]));
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    assert_eq!(shown_text(&json, "Nested"), "Print");
}

fn font(family: &'static str, style: &'static str) -> Kv<'static> {
    o(vec![("family", s(family)), ("style", s(style))])
}

fn px(value: f64) -> Kv<'static> {
    o(vec![("value", f(value)), ("units", e("PIXELS"))])
}

/// A page with TEXT styles 3 (Figtree Medium 14/20) and 4 (Mono Bold 10/12), a main whose text
/// links style 3, and an instance of it whose row for that text sets `row`.
fn styled_label(row: Vec<(&'static str, Kv<'static>)>) -> Value {
    let link = |id: u64| o(vec![("guid", g(id))]);
    let style = |id: u64, pos: &str, family: &'static str, face: &'static str, size: f64, line: f64| {
        node(id, Some((2, pos)), "TEXT", "style", vec![
            ("styleType", e("TEXT")),
            ("fontName", font(family, face)),
            ("fontSize", f(size)),
            ("lineHeight", px(line)),
        ])
    };
    let mut row = row;
    row.insert(0, ("guidPath", o(vec![("guids", arr(vec![g(11)]))])));
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        style(3, "!", "Figtree", "Medium", 14.0, 20.0),
        style(4, "\"", "Mono", "Bold", 10.0, 12.0),
        node(10, Some((1, "!")), "SYMBOL", "Main", vec![]),
        node(11, Some((10, "!")), "TEXT", "Label", vec![
            ("textData", o(vec![("characters", s("Label"))])),
            ("styleIdForText", link(3)),
            ("fontName", font("Figtree", "Medium")),
            ("fontSize", f(14.0)),
        ]),
        node(20, Some((1, "\"")), "INSTANCE", "Inst", vec![("symbolData", o(vec![("symbolID", g(10)), ("symbolOverrides", arr(vec![o(row)]))]))]),
    ];
    mapped(&o(vec![("nodeChanges", arr(nodes))])).json
}

fn typeface(json: &Value) -> (String, String, f64, f64) {
    let style = &named(json, "Inst")["children"][0]["style"];
    (
        style["fontFamily"].as_str().unwrap_or_default().to_owned(),
        style["fontStyle"].as_str().unwrap_or_default().to_owned(),
        style["fontSize"].as_f64().unwrap_or_default(),
        style["lineHeightPx"].as_f64().unwrap_or_default(),
    )
}

#[test]
fn a_linked_text_style_beats_plain_font_overrides() {
    let json = styled_label(vec![("fontName", font("Inter", "Bold")), ("fontSize", f(13.0)), ("lineHeight", px(16.0))]);
    assert_eq!(typeface(&json), ("Figtree".into(), "Medium".into(), 14.0, 20.0));
}

#[test]
fn a_row_that_links_another_style_takes_its_font() {
    let json = styled_label(vec![("styleIdForText", o(vec![("guid", g(4))])), ("fontName", font("Inter", "Bold")), ("fontSize", f(13.0))]);
    assert_eq!(typeface(&json), ("Mono".into(), "Bold".into(), 10.0, 12.0));
}

/// A Selector main holding an Option instance (`option`: its size and derived rows in the
/// Selector), the Option main a horizontal auto layout around one layer (`label`: its type and
/// fields), and a Selector instance that resizes the Option (`outer`: its derived rows). Returns
/// the layer as mapped.
fn resized_option(
    label: (&'static str, Vec<(&'static str, Kv<'static>)>),
    option: (Kv<'static>, Vec<Kv<'static>>),
    outer: Vec<Kv<'static>>,
) -> Value {
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let stack = |w: f64, h: f64| vec![("size", xy(w, h)), ("stackMode", e("HORIZONTAL")), ("stackHorizontalPadding", f(8.0))];
    let option_fields = vec![("size", option.0), ("symbolData", o(vec![("symbolID", g(20))])), ("derivedSymbolData", arr(option.1))];
    let msg = o(vec![(
        "nodeChanges",
        arr(vec![
            node(1, None, "DOCUMENT", "Document", vec![]),
            n(2, 1, "CANVAS", "Page", vec![]),
            n(20, 2, "SYMBOL", "Option", stack(90.0, 28.0)),
            n(21, 20, label.0, "Label", label.1),
            n(10, 2, "SYMBOL", "Selector", stack(320.0, 36.0)),
            n(12, 10, "INSTANCE", "Option slot", option_fields),
            n(30, 2, "INSTANCE", "Selector copy", vec![("size", xy(320.0, 36.0)), ("symbolData", o(vec![("symbolID", g(10))])), ("derivedSymbolData", arr(outer))]),
        ]),
    )]);
    let json = mapped(&msg).json;
    named(&json, "Selector copy")["children"][0]["children"][0].clone()
}

fn size_of(layer: &Value) -> (f64, f64) {
    (layer["size"]["x"].as_f64().unwrap_or(f64::NAN), layer["size"]["y"].as_f64().unwrap_or(f64::NAN))
}

/// Derived rows accumulate: an outer instance that resizes a nested one restates only the layout
/// that changed, and a label sized by its characters keeps the size the nested instance's own rows
/// give (checked on a real file: an Option resized from 113.33 to 99 wide keeps its "Oscuro" label
/// 34 wide, as its centred place of 42.5 shows, where the main's label is 46).
#[test]
fn a_resized_nested_instance_keeps_the_size_of_a_label_sized_by_its_characters() {
    let label = vec![("size", xy(46.0, 20.0)), ("textAutoResize", e("WIDTH_AND_HEIGHT")), ("transform", at(8.0, 4.0))];
    let option = (xy(113.333, 28.0), vec![row(&[21], vec![("size", xy(34.0, 20.0)), ("transform", at(49.667, 4.0))])]);
    let outer = vec![row(&[12], vec![("size", xy(99.0, 28.0)), ("transform", at(105.0, 4.0))]), row(&[12, 21], vec![("transform", at(42.5, 4.0))])];
    let label = resized_option(("TEXT", label), option, outer);
    assert_eq!(size_of(&label), (34.0, 20.0), "{label}");
}

/// A nested instance resized along one axis only keeps the derived sizes along the other (checked
/// on a real file: an Alert kept 320 wide and made 44 high keeps its stretched title 262 wide, its
/// own rows' width, where the main's title is 334).
#[test]
fn a_nested_instance_resized_along_one_axis_keeps_the_derived_sizes_along_the_other() {
    let label = vec![("size", xy(334.0, 20.0)), ("textAutoResize", e("NONE")), ("stackChildAlignSelf", e("STRETCH"))];
    let option = (xy(320.0, 60.0), vec![row(&[21], vec![("size", xy(262.0, 20.0))])]);
    let outer = vec![row(&[12], vec![("size", xy(320.0, 44.0))])];
    let label = resized_option(("TEXT", label), option, outer);
    assert_eq!(size_of(&label).0, 262.0, "{label}");
}

/// A layer that follows the resized nested instance along an axis it was resized along doesn't
/// keep the stale derived size there: its own size is the main's or its constraints'.
#[test]
fn a_resized_nested_instance_drops_the_stale_size_of_a_layer_that_follows_it() {
    let label = vec![("size", xy(46.0, 20.0)), ("textAutoResize", e("NONE")), ("transform", at(8.0, 4.0))];
    let option = (xy(113.333, 28.0), vec![row(&[21], vec![("size", xy(34.0, 20.0))])]);
    let outer = vec![row(&[12], vec![("size", xy(99.0, 28.0))])];
    let label = resized_option(("TEXT", label), option, outer);
    assert_eq!(size_of(&label), (46.0, 20.0), "{label}");
}

/// An auto layout frame that hugs its content keeps its derived size in a resized nested instance
/// (checked on a real file: a Trigger grown from 62 to 227.5 wide keeps its hugging content frame
/// 38 wide, as its centred place of 94.75 shows, where the main's frame is 66).
#[test]
fn a_resized_nested_instance_keeps_the_size_of_a_frame_hugging_its_content() {
    let content = vec![
        ("size", xy(66.0, 20.0)),
        ("stackMode", e("VERTICAL")),
        ("stackCounterSizing", e("RESIZE_TO_FIT_WITH_IMPLICIT_SIZE")),
        ("transform", at(12.0, 4.0)),
    ];
    let option = (xy(62.0, 28.0), vec![row(&[21], vec![("size", xy(38.0, 20.0))])]);
    let outer = vec![row(&[12], vec![("size", xy(227.5, 28.0))]), row(&[12, 21], vec![("transform", at(94.75, 4.0))])];
    let content = resized_option(("FRAME", content), option, outer);
    assert_eq!(size_of(&content), (38.0, 20.0), "{content}");
}

fn place_of(layer: &Value) -> (f64, f64) {
    let t = &layer["relativeTransform"];
    (t[0][2].as_f64().unwrap_or(f64::NAN), t[1][2].as_f64().unwrap_or(f64::NAN))
}

/// An outer instance that relays out a nested one it resizes restates only the places that
/// changed, so the nested instance's own rows still place the rest (checked on a real file: a
/// Secondary button grown from 80 to 85 wide, its icon hidden, keeps its label at its own row's
/// x of 12, the padding, where the main's label sits at 34 after the icon).
#[test]
fn a_relaid_out_nested_instance_keeps_the_places_its_own_rows_give() {
    let label = vec![("size", xy(46.0, 20.0)), ("textAutoResize", e("WIDTH_AND_HEIGHT")), ("transform", at(34.0, 8.0))];
    let option = (xy(80.0, 36.0), vec![row(&[21], vec![("size", xy(56.0, 20.0)), ("transform", at(12.0, 8.0))])]);
    let outer = vec![row(&[12], vec![("size", xy(85.0, 36.0))]), row(&[12, 21], vec![("size", xy(61.0, 20.0))])];
    let label = resized_option(("TEXT", label), option, outer);
    assert_eq!((place_of(&label), size_of(&label)), ((12.0, 8.0), (61.0, 20.0)), "{label}");
}

/// An outer instance that resizes a nested one without laying it out again (no rows below it)
/// leaves the nested instance's own places stale: its layers keep the main's.
#[test]
fn a_nested_instance_resized_without_a_new_layout_drops_its_own_places() {
    let label = vec![("size", xy(46.0, 20.0)), ("textAutoResize", e("WIDTH_AND_HEIGHT")), ("transform", at(34.0, 8.0))];
    let option = (xy(80.0, 36.0), vec![row(&[21], vec![("size", xy(56.0, 20.0)), ("transform", at(12.0, 8.0))])]);
    let outer = vec![row(&[12], vec![("size", xy(85.0, 36.0))])];
    let label = resized_option(("TEXT", label), option, outer);
    assert_eq!(place_of(&label), (34.0, 8.0), "{label}");
}

/// The label of an Option (a horizontal auto layout, `option_fields` its extra fields) as a Selector
/// copy resizes it wider, relaying it out without rows below it. `lead` (its extra fields) is a
/// layer before the label in the Option main; the label is at `main_x` there and at `row_x` in the
/// Option's own derived rows, at y 10 in both. Returns the label as mapped.
fn stale_label(option_fields: Vec<(&'static str, Kv<'static>)>, lead: Option<Vec<(&'static str, Kv<'static>)>>, main_x: f64, row_x: f64) -> Value {
    let n = |id: u64, parent: u64, ty: &'static str, name: &str, more| node(id, Some((parent, &format!("{id:04}"))), ty, name, more);
    let mut option_main = vec![("size", xy(90.0, 36.0)), ("stackMode", e("HORIZONTAL"))];
    option_main.extend(option_fields);
    let mut nodes = vec![
        node(1, None, "DOCUMENT", "Document", vec![]),
        n(2, 1, "CANVAS", "Page", vec![]),
        n(20, 2, "SYMBOL", "Option", option_main),
    ];
    if let Some(mut fields) = lead {
        fields.extend([("size", xy(80.0, 20.0)), ("textAutoResize", e("WIDTH_AND_HEIGHT")), ("transform", at(0.0, 10.0))]);
        nodes.push(n(19, 20, "TEXT", "Lead", fields));
    }
    let label = vec![("size", xy(38.0, 16.0)), ("textAutoResize", e("WIDTH_AND_HEIGHT")), ("transform", at(main_x, 10.0))];
    let option = vec![("size", xy(90.0, 36.0)), ("symbolData", o(vec![("symbolID", g(20))])), ("derivedSymbolData", arr(vec![row(&[21], vec![("transform", at(row_x, 10.0))])]))];
    nodes.extend([
        n(21, 20, "TEXT", "Label", label),
        n(10, 2, "SYMBOL", "Selector", vec![("size", xy(320.0, 36.0)), ("stackMode", e("HORIZONTAL"))]),
        n(12, 10, "INSTANCE", "Option slot", option),
        n(30, 2, "INSTANCE", "Selector copy", vec![
            ("size", xy(320.0, 36.0)),
            ("symbolData", o(vec![("symbolID", g(10))])),
            ("derivedSymbolData", arr(vec![row(&[12], vec![("size", xy(100.0, 36.0))])])),
        ]),
    ]);
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let children = named(&json, "Selector copy")["children"][0]["children"].as_array().cloned().unwrap_or_default();
    children.into_iter().find(|c| c["name"] == "Label").unwrap_or_default()
}

/// A stale row's place holds along an axis the stale layout didn't resize (here the height: the
/// width grew, so the x is the main's, and the y is the row's).
#[test]
fn a_stale_row_keeps_its_place_along_an_axis_the_resize_left_alone() {
    let json = {
        let label = vec![("size", xy(46.0, 20.0)), ("textAutoResize", e("WIDTH_AND_HEIGHT")), ("transform", at(34.0, 8.0))];
        let option = (xy(80.0, 36.0), vec![row(&[21], vec![("size", xy(56.0, 20.0)), ("transform", at(12.0, 9.0))])]);
        let outer = vec![row(&[12], vec![("size", xy(85.0, 36.0))])];
        resized_option(("TEXT", label), option, outer)
    };
    assert_eq!(place_of(&json), (34.0, 9.0), "{json}");
}

/// Along a resized axis the row's place holds when the layout packs from the start and no layer
/// ahead grows (checked on a real file: a label after a text sized by its characters, x 60 where
/// the main's is 100).
#[test]
fn a_stale_row_keeps_its_place_on_a_start_aligned_axis_after_fixed_siblings() {
    let label = stale_label(vec![], Some(vec![]), 100.0, 60.0);
    assert_eq!(place_of(&label), (60.0, 10.0), "{label}");
}

#[test]
fn a_stale_row_drops_its_place_when_a_preceding_sibling_grows() {
    let label = stale_label(vec![], Some(vec![("stackChildPrimaryGrow", f(1.0))]), 100.0, 60.0);
    assert_eq!(place_of(&label), (100.0, 10.0), "{label}");
}

#[test]
fn a_stale_row_drops_its_place_on_a_resized_axis_that_is_not_start_aligned() {
    let label = stale_label(vec![("stackPrimaryAlignItems", e("CENTER"))], Some(vec![]), 100.0, 60.0);
    assert_eq!(place_of(&label), (100.0, 10.0), "{label}");
}

/// With no layer ahead of it, a stale row on a resized, start-aligned axis takes the main's place:
/// the row's own x (60) gives way to the main's (100).
#[test]
fn a_stale_row_on_a_first_child_keeps_the_mains_place() {
    let label = stale_label(vec![], None, 100.0, 60.0);
    assert_eq!(place_of(&label), (100.0, 10.0), "{label}");
}

/// A page with TEXT styles 3 (Figtree Medium 14/20) and 4 (Mono Bold 10/12), and one layer `Mixed`
/// linking style 3 whose characters "abcd" run through override entries `table` by `ids`.
fn mixed_label(ids: [u64; 4], table: Vec<Kv<'static>>) -> Value {
    let link = |id: u64| o(vec![("guid", g(id))]);
    let style = |id: u64, pos: &str, family: &'static str, face: &'static str, size: f64, line: f64| {
        node(id, Some((2, pos)), "TEXT", "style", vec![
            ("styleType", e("TEXT")),
            ("fontName", font(family, face)),
            ("fontSize", f(size)),
            ("lineHeight", px(line)),
        ])
    };
    let td = o(vec![("characters", s("abcd")), ("characterStyleIDs", arr(ids.iter().map(|i| u(*i)).collect())), ("styleOverrideTable", arr(table))]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        style(3, "!", "Figtree", "Medium", 14.0, 20.0),
        style(4, "\"", "Mono", "Bold", 10.0, 12.0),
        node(10, Some((1, "!")), "TEXT", "Mixed", vec![
            ("textData", td),
            ("styleIdForText", link(3)),
            ("fontName", font("Figtree", "Medium")),
            ("fontSize", f(14.0)),
        ]),
    ];
    mapped(&o(vec![("nodeChanges", arr(nodes))])).json
}

#[test]
fn a_run_that_links_its_own_text_style_takes_that_styles_type() {
    let link = |id: u64| o(vec![("guid", g(id))]);
    let entry = |id: u64, more: Vec<(&'static str, Kv<'static>)>| {
        let mut fields = vec![("styleID", u(id)), ("styleIdForText", link(4)), ("fillPaints", arr(vec![solid(1.0, 0.0, 0.0)]))];
        fields.extend(more);
        o(fields)
    };
    // Run 7 links style 4 alone; run 8 links it and overrides its face and decoration.
    let json = mixed_label([0, 7, 8, 8], vec![
        entry(7, vec![]),
        entry(8, vec![("fontName", font("Inter", "Regular")), ("textDecoration", e("STRIKETHROUGH"))]),
    ]);
    let table = &named(&json, "Mixed")["styleOverrideTable"];
    let run = |id: &str| {
        let r = &table[id];
        (
            r["fontFamily"].as_str().unwrap_or_default().to_owned(),
            r["fontStyle"].as_str().unwrap_or_default().to_owned(),
            r["fontSize"].as_f64().unwrap_or_default(),
            r["lineHeightPx"].as_f64().unwrap_or_default(),
            r["textDecoration"].as_str().unwrap_or_default().to_owned(),
        )
    };
    assert_eq!(run("7"), ("Mono".into(), "Bold".into(), 10.0, 12.0, "NONE".into()));
    assert_eq!(run("8"), ("Inter".into(), "Regular".into(), 10.0, 12.0, "STRIKETHROUGH".into()));
    assert_eq!(table["7"]["fills"].as_array().map(Vec::len), Some(1));
}

/// A main `Item` whose text "Same" (bound to TEXT property 70) runs bold through entry 1, and an
/// instance `Inst` assigning `value` to that property.
fn same_text_doc(value: Kv<'static>) -> Value {
    let defs = arr(vec![o(vec![("id", g(70)), ("name", s("Label")), ("type", e("TEXT")), ("initialValue", text_value("Same"))])]);
    let td = o(vec![
        ("characters", s("Same")),
        ("characterStyleIDs", arr(vec![u(1), u(1), u(1), u(1)])),
        ("styleOverrideTable", arr(vec![o(vec![("styleID", u(1)), ("fontName", font("Inter", "Bold"))])])),
    ]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(10, Some((1, "!")), "SYMBOL", "Item", vec![("componentPropDefs", defs)]),
        node(11, Some((10, "!")), "TEXT", "Text", vec![("textData", td), ("parameterConsumptionMap", prop_ref(70, "TEXT_DATA"))]),
        instance_of(30, "Inst", 10, vec![o(vec![("defID", g(70)), ("value", value)])]),
    ];
    mapped(&o(vec![("nodeChanges", arr(nodes))])).json
}

#[test]
fn a_property_value_with_its_own_runs_restyles_the_same_text() {
    let own = o(vec![
        ("characters", s("Same")),
        ("characterStyleIDs", arr(vec![u(2), u(2), u(2), u(2)])),
        ("styleOverrideTable", arr(vec![o(vec![("styleID", u(2)), ("textDecoration", e("STRIKETHROUGH"))])])),
    ]);
    let json = same_text_doc(o(vec![("textValue", own)]));
    let text = &named(&json, "Inst")["children"][0];
    assert_eq!(text["characterStyleOverrides"], serde_json::json!([2, 2, 2, 2]));
    assert_eq!(text["styleOverrideTable"]["2"]["textDecoration"], "STRIKETHROUGH");
    assert!(text["styleOverrideTable"].get("1").is_none());
}

#[test]
fn a_property_value_without_runs_clears_the_layers_runs_for_the_same_text() {
    let json = same_text_doc(text_value("Same"));
    let text = &named(&json, "Inst")["children"][0];
    assert_eq!(text["characters"], "Same");
    assert!(text.get("characterStyleOverrides").is_none());
    assert!(text.get("styleOverrideTable").is_none());
}

#[test]
fn colour_expressions_that_fan_out_resolve_in_bounded_work() {
    // Each variable is COMPOSE_COLOR over 50 aliases of the one before: evaluating every
    // argument would take 50^depth steps. Only the colour and percentage are read.
    let modes = arr(vec![o(vec![("id", g(90)), ("name", s("Light")), ("sortPosition", s("!"))])]);
    let colour = |id: u64, data: Kv<'static>| {
        node(id, Some((2, "\"")), "VARIABLE", "v", vec![
            ("variableSetID", o(vec![("guid", g(4))])),
            ("variableResolvedType", e("COLOR")),
            ("variableDataValues", o(vec![("entries", arr(vec![o(vec![("modeID", g(90)), ("variableData", data)])]))])),
        ])
    };
    let mut nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(2, Some((0, "~")), "CANVAS", "Internal", vec![("internalOnly", Kv::Bool(true))]),
        node(4, Some((2, "!")), "VARIABLE_SET", "Theme", vec![("variableSetModes", modes)]),
        colour(10, o(vec![("value", o(vec![("colorValue", rgb(0.1, 0.2, 0.3))])), ("dataType", e("COLOR"))])),
    ];
    for id in 11..40 {
        let args = (0..50).map(|_| alias_data(id - 1)).collect();
        let value = o(vec![("expressionValue", o(vec![("expressionFunction", e("COMPOSE_COLOR")), ("expressionArguments", arr(args))]))]);
        nodes.push(colour(id, o(vec![("value", value), ("dataType", e("EXPRESSION"))])));
    }
    let msg = o(vec![("nodeChanges", arr(nodes))]);
    let start = std::time::Instant::now();
    mapped(&msg);
    assert!(start.elapsed() < std::time::Duration::from_secs(5), "{:?}", start.elapsed());
}

/// Definition ids are unique per component, not per file: a variant's copy of its set's property
/// resolves through that set even when another component defines a property under the same id
/// (a library copy and a local component, say), for the layer reading it and the instance
/// assigning it.
#[test]
fn a_variants_copy_of_a_property_resolves_through_its_own_set_when_another_component_reuses_the_id() {
    let defs = arr(vec![o(vec![("id", g(70)), ("name", s("Label")), ("type", e("TEXT")), ("initialValue", text_value("default"))])]);
    let copies = arr(vec![o(vec![("id", g(71)), ("parentPropDefId", g(70))])]);
    let other = arr(vec![o(vec![
        ("id", g(71)),
        ("name", s("Show Decoration")),
        ("type", e("BOOL")),
        ("initialValue", o(vec![("boolValue", Kv::Bool(true))])),
    ])]);
    let nodes = vec![
        node(0, None, "DOCUMENT", "Document", vec![]),
        node(1, Some((0, "!")), "CANVAS", "Page A", vec![]),
        node(20, Some((1, "!")), "FRAME", "Set", vec![("componentPropDefs", defs)]),
        node(21, Some((20, "!")), "SYMBOL", "Variant", vec![("componentPropDefs", copies)]),
        node(121, Some((21, "!")), "TEXT", "Shown", vec![
            ("textData", o(vec![("characters", s("A main"))])),
            ("parameterConsumptionMap", prop_ref(71, "TEXT_DATA")),
        ]),
        node(60, Some((1, "\"")), "SYMBOL", "Other", vec![("componentPropDefs", other)]),
        instance_of(30, "Inst", 21, vec![text_assignment(71, "mine")]),
    ];
    let json = mapped(&o(vec![("nodeChanges", arr(nodes))])).json;
    let refs = &named(&json, "Shown")["componentPropertyReferences"];
    assert!(refs["characters"].as_str().is_some_and(|n| n.starts_with("Label")), "{refs}");
    let inst = named(&json, "Inst").to_string();
    assert!(inst.contains("Label") && !inst.contains("Show Decoration"), "{inst}");
    assert_eq!(shown_text(&json, "Inst"), "mine");
}
