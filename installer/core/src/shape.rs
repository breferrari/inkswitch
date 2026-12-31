//! How a reader looks from the front, so that the page can draw it. `profiles/models.toml` says how the data is written.

use toml::{Table as Toml, Value};

use crate::models::plain;
use crate::profile::{wrong, ProfileError};

/// The front of a reader. All lengths are in hundredths of a millimetre, from the top left of the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    /// Width and height.
    pub body: [u32; 2],
    /// The radius of the corners, if it is known.
    pub corner: Option<u32>,
    /// Left, top, width and height of the picture.
    pub screen: [u32; 4],
    /// The keys, none twice at one place.
    pub keys: Vec<Key>,
}

/// One key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// What it is called.
    pub role: String,
    /// Where it is.
    pub place: Place,
}

/// Where a key is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// On an edge, from this place on and as long as this.
    Edge(Edge, [u32; 2]),
    /// On the front, seen: left, top, width and height.
    Front([u32; 4]),
    /// On the front, only touched: the middle, and how far across.
    Touch([u32; 3]),
}

/// An edge of the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The left one, measured from the top.
    Left,
    /// The right one, measured from the top.
    Right,
    /// The top one, measured from the left.
    Top,
}

/// Reads a shape.
///
/// # Errors
/// If a part is missing or lies outside the body.
pub(crate) fn shape(table: &Toml) -> Result<Shape, ProfileError> {
    let body @ [width, height] = numbers(table, "body")?;
    let corner = table.contains_key("corner").then(|| number(table, "corner")).transpose()?;
    let screen = numbers(table, "screen")?;
    let inside = |[x, y, w, h]: [u32; 4]| w > 0 && h > 0 && x + w <= width && y + h <= height;
    if !inside(screen) || corner.is_some_and(|radius| 2 * radius > width.min(height)) {
        return Err(wrong("the shape does not fit its body"));
    }
    let read = |key: &Value| {
        let key = key.as_table().ok_or_else(|| wrong("keys"))?;
        let role = plain(key, "role")?;
        let place = place(key)?;
        let fits = match place {
            Place::Edge(edge, [at, long]) => long > 0 && at + long <= if edge == Edge::Top { width } else { height },
            Place::Front(front) => inside(front),
            Place::Touch([x, y, across]) => {
                let half = across / 2;
                x >= half && y >= half && inside([x - half, y - half, across, across])
            }
        };
        if fits {
            Ok(Key { role, place })
        } else {
            Err(wrong(&format!("the key {role} is not on the body")))
        }
    };
    let keys = table.get("keys").and_then(Value::as_array).ok_or_else(|| wrong("keys"))?;
    let keys = keys.iter().map(read).collect::<Result<Vec<Key>, _>>()?;
    if keys.iter().enumerate().any(|(i, key)| keys[..i].iter().any(|other| other.place == key.place)) {
        return Err(wrong("two keys are at one place"));
    }
    Ok(Shape { body, corner, screen, keys })
}

fn place(key: &Toml) -> Result<Place, ProfileError> {
    match (key.contains_key("edge"), key.contains_key("front"), key.contains_key("touch")) {
        (true, false, false) => {
            let edge = match plain(key, "edge")?.as_str() {
                "left" => Edge::Left,
                "right" => Edge::Right,
                "top" => Edge::Top,
                _ => return Err(wrong("edge")),
            };
            Ok(Place::Edge(edge, [number(key, "at")?, number(key, "long")?]))
        }
        (false, true, false) => numbers(key, "front").map(Place::Front),
        (false, false, true) => numbers(key, "touch").map(Place::Touch),
        _ => Err(wrong("a key needs one of edge, front and touch")),
    }
}

fn numbers<const N: usize>(table: &Toml, key: &str) -> Result<[u32; N], ProfileError> {
    let all = table.get(key).and_then(Value::as_array).ok_or_else(|| wrong(key))?;
    let all = all.iter().map(hundredths).collect::<Option<Vec<u32>>>().ok_or_else(|| wrong(key))?;
    all.try_into().map_err(|_| wrong(key))
}

fn number(table: &Toml, key: &str) -> Result<u32, ProfileError> {
    table.get(key).and_then(hundredths).ok_or_else(|| wrong(key))
}

/// Millimetres as hundredths. No reader is a metre long, so what is longer is a slip.
fn hundredths(value: &Value) -> Option<u32> {
    #[allow(clippy::cast_precision_loss)] // small numbers, and the range below refuses the others
    let length = value.as_float().or_else(|| value.as_integer().map(|whole| whole as f64))?;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    (0.0..1000.0).contains(&length).then(|| (length * 100.0).round() as u32)
}
