//! A data graphic definition as the commands say it: the JSON they take and the JSON they answer, which is the same, so that what a command answers can be given back.
//!
//! Params are hostile (`AGENTS.md`): an object holds only the keys named, a list and a text are capped, and a refusal is in words.

use serde_json::{Map, Value, json};

use crate::draw::data_graphic::definition::{
    Assignment, ColoringMethod, Definition, Horizontal, Item, ItemType, MAX_ASSIGNMENTS, MAX_DETAIL_NAME_CHARS, MAX_DETAILS, MAX_FIELD_CHARS,
    MAX_ITEMS, MAX_VALUE_CHARS, Matches, Operand, OperandKind, Operator, Position, RULES, Rule, Vertical, default_details, initial_rules,
    is_unwritable,
};
use crate::draw::data_graphic::{bar_styles, share_of, theme_of_rgb};
use crate::error::{EngineError, Result, bad, shown};
use crate::formatting::{Paint, parse_paint};

/// The keys of an item.
const ITEM_KEYS: [&str; 12] = [
    "type",
    "field",
    "style",
    "details",
    "rules",
    "coloring_method",
    "assignments",
    "other_assignments",
    "use_default_position",
    "horizontal",
    "vertical",
    "tag",
];

/// `value` as an object that holds no key but those of `keys`.
fn object<'a>(value: &'a Value, what: &str, keys: &[&str], cmd: &str) -> Result<&'a Map<String, Value>> {
    let Value::Object(map) = value else { return Err(bad(cmd, format!("{what} must be an object"))) };
    match map.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(unknown) => Err(bad(cmd, format!("{what} has no `{}`; it takes {}", shown(unknown), keys.join(", ")))),
        None => Ok(map),
    }
}

/// The member `key` of `map`, where there is one that is not `null`.
fn member<'a>(map: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    map.get(key).filter(|v| !v.is_null())
}

/// `text` where it is at most `most` characters and holds no control characters.
fn checked(text: &str, what: &str, most: usize, cmd: &str) -> Result<String> {
    if text.chars().count() > most {
        return Err(bad(cmd, format!("{what} is at most {most} characters")));
    }
    if text.chars().any(is_unwritable) {
        return Err(bad(cmd, format!("{what} holds no control characters")));
    }
    Ok(text.to_owned())
}

/// What `true` and `false` are written as in a style's setting, as the dialog writes them.
const SETTING_TRUTHS: [&str; 2] = ["Yes", "No"];

/// What `true` and `false` are written as in a value a rule or an assignment compares with: what a Boolean Shape Data field shows.
const VALUE_TRUTHS: [&str; 2] = ["TRUE", "FALSE"];

/// The text a value gives: a text, a number, or a truth in the words of `truths`.
fn scalar(value: &Value, truths: [&str; 2], what: &str, cmd: &str) -> Result<String> {
    let [yes, no] = truths;
    let text = match value {
        Value::String(text) => text.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(truth) => (if *truth { yes } else { no }).to_owned(),
        _ => return Err(bad(cmd, format!("{what} must be text, a number or true or false"))),
    };
    checked(&text, what, MAX_VALUE_CHARS, cmd)
}

fn text_member<'a>(map: &'a Map<String, Value>, key: &str, cmd: &str) -> Result<Option<&'a str>> {
    match member(map, key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
    }
}

/// The horizontal value `v` gives: a word of or its number, 0 to 6.
fn horizontal(v: &Value, cmd: &str) -> Result<Horizontal> {
    let found = match v {
        Value::String(word) => Horizontal::parse(word),
        _ => v.as_u64().and_then(Horizontal::from_value),
    };
    found.ok_or_else(|| {
        let words: Vec<&str> = Horizontal::ALL.iter().map(|h| h.word()).collect();
        bad(cmd, format!("`horizontal` is a number from 0 to 6 or one of {}", words.join(", ")))
    })
}

/// The vertical value `v` gives: a word of or its number, 0 to 6.
fn vertical(v: &Value, cmd: &str) -> Result<Vertical> {
    let found = match v {
        Value::String(word) => Vertical::parse(word),
        _ => v.as_u64().and_then(Vertical::from_value),
    };
    found.ok_or_else(|| {
        let words: Vec<&str> = Vertical::ALL.iter().map(|p| p.word()).collect();
        bad(cmd, format!("`vertical` is a number from 0 to 6 or one of {}", words.join(", ")))
    })
}

/// A definition's default position as `default_position` gives it, a part left out staying as it is in `base`.
pub(super) fn default_position(value: &Value, base: Position, cmd: &str) -> Result<Position> {
    let map = object(value, "`default_position`", &["horizontal", "vertical"], cmd)?;
    Ok(Position {
        horizontal: member(map, "horizontal").map(|v| horizontal(v, cmd)).transpose()?.unwrap_or(base.horizontal),
        vertical: member(map, "vertical").map(|v| vertical(v, cmd)).transpose()?.unwrap_or(base.vertical),
    })
}

/// A data field: a label in braces, or an expression that reads as one.
fn field(text: &str, cmd: &str) -> Result<String> {
    let text = checked(text, "`field`", MAX_FIELD_CHARS, cmd)?;
    let refuse = || bad(cmd, format!("`field` is a Shape Data label in braces, like {{Cost}}, or a ShapeSheet expression; not `{}`", shown(&text)));
    if let Some(rest) = text.strip_prefix('{') {
        match rest.strip_suffix('}') {
            Some(label) if !label.trim().is_empty() && !label.contains(['{', '}']) => Ok(text.clone()),
            _ => Err(refuse()),
        }
    } else if !text.trim().is_empty() && diacraft_formula::parse(&text).ast.is_ok() {
        Ok(text.clone())
    } else {
        Err(refuse())
    }
}

/// The style `item` names for its type, in the spelling DiaCraft uses.
fn style(kind: ItemType, name: &str, cmd: &str) -> Result<String> {
    kind.styles()
        .iter()
        .find(|s| s.eq_ignore_ascii_case(name))
        .map(|s| (*s).to_owned())
        .ok_or_else(|| bad(cmd, format!("there is no {} style `{}`; the styles are {}", kind.caption(), shown(name), kind.styles().join(", "))))
}

/// The details of a style: the ones it starts with, with what `given` says in their places, and after them the others `given` names.
fn details(kind: ItemType, style: &str, given: Option<&Value>, cmd: &str) -> Result<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = default_details(kind, style).iter().map(|(n, v)| ((*n).to_owned(), (*v).to_owned())).collect();
    let Some(given) = given else { return Ok(out) };
    let Value::Object(map) = given else { return Err(bad(cmd, "`details` must be an object of names and values")) };
    if map.len() > MAX_DETAILS {
        return Err(bad(cmd, format!("`details` holds at most {MAX_DETAILS} settings")));
    }
    for (name, value) in map {
        let name = checked(name, "the name of a detail", MAX_DETAIL_NAME_CHARS, cmd)?;
        if name.trim().is_empty() {
            return Err(bad(cmd, "a detail has a name"));
        }
        let value = scalar(value, SETTING_TRUTHS, "the value of a detail", cmd)?;
        let at = out.iter().position(|(n, _)| n.eq_ignore_ascii_case(&name));
        if let Some(at) = at {
            if let Some(found) = out.get_mut(at) {
                found.1 = value;
            }
        } else {
            out.push((name, value));
        }
    }
    if out.len() > MAX_DETAILS {
        return Err(bad(cmd, format!("`details` holds at most {MAX_DETAILS} settings")));
    }
    if kind == ItemType::DataBar && bar_styles::takes_fields(style) {
        further_fields(&mut out, cmd)?;
    }
    Ok(out)
}

/// Field 2 to Field 5 of a data bar that draws several values name a data field each, as `field` does, or `[Not used]`, which a blank is too.
fn further_fields(details: &mut [(String, String)], cmd: &str) -> Result<()> {
    for (name, value) in details.iter_mut().filter(|(name, _)| bar_styles::field_number(name).is_some()) {
        if value.trim().is_empty() || value.trim().eq_ignore_ascii_case(bar_styles::NOT_USED) {
            *value = bar_styles::NOT_USED.to_owned();
        } else if field(value, cmd).is_err() {
            return Err(bad(
                cmd,
                format!(
                    "`{name}` is {}, a Shape Data label in braces, like {{Cost}}, or a ShapeSheet expression; not `{}`",
                    bar_styles::NOT_USED,
                    shown(value)
                ),
            ));
        }
    }
    Ok(())
}

/// The ends of a data bar, where its details name them: two numbers, the Maximum Value above the Minimum Value.
fn bar_ends(details: &[(String, String)], cmd: &str) -> Result<()> {
    let end = |name: &str, otherwise: f64| match details.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        None => Ok(otherwise),
        Some((_, text)) => diacraft_calc::parse_decimal(text.trim())
            .filter(|n| n.is_finite())
            .ok_or_else(|| bad(cmd, format!("`{name}` of a data bar must be a number, not `{}`", shown(text)))),
    };
    let (min, max) = (end("Minimum Value", 0.0)?, end("Maximum Value", 100.0)?);
    if share_of(min, min, max).is_none() {
        return Err(bad(cmd, format!("the Maximum Value of a data bar ({max}) must be above its Minimum Value ({min})")));
    }
    Ok(())
}

/// An operand: `{kind, value}`, or a text or a number for a value typed.
fn operand(value: &Value, cmd: &str) -> Result<Option<Operand>> {
    match value {
        Value::Null => Ok(None),
        Value::Object(_) => {
            let map = object(value, "an operand", &["kind", "value"], cmd)?;
            let kind = match text_member(map, "kind", cmd)? {
                None => OperandKind::Value,
                Some(word) => OperandKind::parse(word).ok_or_else(|| {
                    let words: Vec<&str> = OperandKind::ALL.iter().map(|k| k.word()).collect();
                    bad(cmd, format!("an operand's `kind` is one of {}", words.join(", ")))
                })?,
            };
            let text = member(map, "value").map(|v| scalar(v, VALUE_TRUTHS, "an operand", cmd)).transpose()?;
            Ok(text.map(|text| Operand { kind, text }))
        }
        _ => Ok(Some(Operand { kind: OperandKind::Value, text: scalar(value, VALUE_TRUTHS, "an operand", cmd)? })),
    }
}

/// One rule: `{operator, operands?}`.
fn rule(value: &Value, cmd: &str) -> Result<Rule> {
    let map = object(value, "a rule", &["operator", "operands"], cmd)?;
    let word = text_member(map, "operator", cmd)?.ok_or_else(|| bad(cmd, "a rule has an `operator`"))?;
    let operator = Operator::parse(word).ok_or_else(|| {
        let words: Vec<&str> = Operator::ALL.iter().map(|o| o.word()).collect();
        bad(cmd, format!("there is no operator `{}`; the operators are {}", shown(word), words.join(", ")))
    })?;
    let given: &[Value] = match member(map, "operands") {
        None => &[],
        Some(Value::Array(items)) => items,
        Some(_) => return Err(bad(cmd, "`operands` must be an array")),
    };
    if given.len() > operator.operands() {
        let most = match operator.operands() {
            0 => "no operand",
            1 => "one operand",
            _ => "two operands",
        };
        return Err(bad(cmd, format!("`{}` takes {most}", operator.word())));
    }
    let at = |n: usize| given.get(n).map_or(Ok(None), |v| operand(v, cmd));
    Ok(Rule { operator, first: at(0)?, second: at(1)? })
}

/// The five rules of an item of the icon set `style`; `None` is the ones the set starts with.
fn rules(given: Option<&Value>, style: &str, cmd: &str) -> Result<Vec<Rule>> {
    match given {
        None => Ok(initial_rules(style)),
        Some(Value::Array(items)) if items.len() == RULES => items.iter().map(|r| rule(r, cmd)).collect(),
        Some(_) => Err(bad(
            cmd,
            format!("an icon set has exactly {RULES} rules: `rules` is an array of {RULES} (an unused one is {{\"operator\": \"not_used\"}})"),
        )),
    }
}

/// A colour of an assignment, in DiaCraft's spelling: `#rrggbb` or `theme:accent2`. `default` (Use Default) is a colour of the text alone. A fill may also be the colour as a file of the
/// reference app holds it, the THEME of an RGB colour (`Theme(RGB(191, 64, 64))`), which is kept as it is written.
fn colour(value: &Value, key: &str, of_text: bool, cmd: &str) -> Result<Option<String>> {
    let Value::String(text) = value else { return Err(bad(cmd, format!("`{key}` must be a colour as text"))) };
    if !of_text && theme_of_rgb(text).is_some() {
        return Ok(Some(text.trim().to_owned()));
    }
    match parse_paint(text, key, false).map_err(|p| p.into_engine(cmd))? {
        Paint::Colour(rgb) => Ok(Some(rgb.hex())),
        Paint::Theme(pick) => Ok(Some(pick.word())),
        Paint::Default if of_text => Ok(None),
        _ => Err(bad(cmd, format!("`{key}` must be a colour like #3C78D8 or a colour of the theme like theme:accent2"))),
    }
}

/// One row of Color assignments: `{value, fill, text_color?}` for a value, `{from, to, fill?, text_color?}` for a range. A range row's `fill` may be left out and any row's may be `null`: no
/// colour, which for a range row the shape works out from the drawing's theme by the row's place, and a unique-value row colours nothing with.
fn assignment(value: &Value, method: ColoringMethod, cmd: &str) -> Result<Assignment> {
    let keys: &[&str] = match method {
        ColoringMethod::Unique => &["value", "fill", "text_color"],
        ColoringMethod::Range => &["from", "to", "fill", "text_color"],
    };
    let map = object(value, "a colour assignment", keys, cmd)?;
    let needed = |key: &str| -> Result<String> {
        match member(map, key) {
            Some(v) => scalar(v, VALUE_TRUTHS, "a value of a colour assignment", cmd),
            None => Err(bad(cmd, format!("a colour assignment of the method `{}` needs `{key}`", method.word()))),
        }
    };
    let matches = match method {
        ColoringMethod::Unique => Matches::Value(needed("value")?),
        // The pair is kept as typed, even a bottom above its top.
        ColoringMethod::Range => Matches::Range { from: needed("from")?, to: needed("to")? },
    };
    // A row with no fill has no colour: a range row shows the drawing theme's fill mixed with white, and a unique-value row colours nothing. A range row may leave `fill` out; a unique-value
    // row says `null` for none, so that what `list` answers can be given back.
    let fill = match (map.get("fill"), method) {
        (Some(Value::Null), _) | (None, ColoringMethod::Range) => String::new(),
        (None, ColoringMethod::Unique) => return Err(bad(cmd, "a colour assignment needs `fill`, a colour or null for none")),
        (Some(fill), _) => colour(fill, "fill", false, cmd)?.ok_or_else(|| bad(cmd, "`fill` must be a colour"))?,
    };
    let text_color = member(map, "text_color").map(|v| colour(v, "text_color", true, cmd)).transpose()?.flatten();
    Ok(Assignment { matches, fill, text_color })
}

/// An item, in a definition whose default position is `default`.
pub(super) fn item(value: &Value, default: Position, cmd: &str) -> Result<Item> {
    let map = object(value, "an item", &ITEM_KEYS, cmd)?;
    let word = text_member(map, "type", cmd)?.ok_or_else(|| bad(cmd, "an item has a `type`"))?;
    let kind = ItemType::parse(word).ok_or_else(|| {
        let words: Vec<&str> = ItemType::ALL.iter().map(|t| t.word()).collect();
        bad(cmd, format!("there is no item type `{}`; the types are {}", shown(word), words.join(", ")))
    })?;
    let name = text_member(map, "field", cmd)?.ok_or_else(|| bad(cmd, "an item has a `field`"))?;
    let mut item = Item::new(kind, &field(name, cmd)?);
    // What a type does not have is refused in words.
    let of = |key: &str, types: &[ItemType]| match member(map, key) {
        Some(_) if !types.contains(&kind) => Err(bad(cmd, format!("a {} item has no `{key}`", kind.caption()))),
        found => Ok(found),
    };
    const DRAWN: [ItemType; 3] = [ItemType::Text, ItemType::DataBar, ItemType::IconSet];
    if let Some(v) = of("style", &DRAWN)? {
        let Value::String(name) = v else { return Err(bad(cmd, "`style` must be text")) };
        item.style = style(kind, name, cmd)?;
    }
    item.details = details(kind, &item.style, of("details", &DRAWN)?, cmd)?;
    if kind == ItemType::DataBar {
        bar_ends(&item.details, cmd)?;
    }
    let given_rules = of("rules", &[ItemType::IconSet])?;
    if kind == ItemType::IconSet {
        item.rules = rules(given_rules, &item.style, cmd)?;
    }
    if let Some(v) = of("coloring_method", &[ItemType::ColorByValue])? {
        let found = v.as_str().and_then(ColoringMethod::parse);
        item.coloring = found.ok_or_else(|| bad(cmd, "`coloring_method` is unique or range"))?;
    }
    if let Some(v) = of("assignments", &[ItemType::ColorByValue])? {
        let Value::Array(rows) = v else { return Err(bad(cmd, "`assignments` must be an array")) };
        if rows.len() > MAX_ASSIGNMENTS {
            return Err(bad(cmd, format!("a Color by Value item has at most {MAX_ASSIGNMENTS} colour assignments")));
        }
        item.assignments = rows.iter().map(|r| assignment(r, item.coloring, cmd)).collect::<Result<_>>()?;
    }
    if let Some(v) = of("other_assignments", &[ItemType::ColorByValue])? {
        let Value::Array(rows) = v else { return Err(bad(cmd, "`other_assignments` must be an array")) };
        if rows.len() > MAX_ASSIGNMENTS {
            return Err(bad(cmd, format!("a Color by Value item has at most {MAX_ASSIGNMENTS} colour assignments in `other_assignments`")));
        }
        // The rows of the method the item does not use.
        let other = match item.coloring {
            ColoringMethod::Unique => ColoringMethod::Range,
            ColoringMethod::Range => ColoringMethod::Unique,
        };
        item.other_assignments = rows.iter().map(|r| assignment(r, other, cmd)).collect::<Result<_>>()?;
    }
    let (h, v) = (of("horizontal", &DRAWN)?, of("vertical", &DRAWN)?);
    item.position = Position {
        horizontal: h.map(|x| horizontal(x, cmd)).transpose()?.unwrap_or(default.horizontal),
        vertical: v.map(|x| vertical(x, cmd)).transpose()?.unwrap_or(default.vertical),
    };
    item.use_default_position = match member(map, "use_default_position") {
        None => h.is_none() && v.is_none(),
        Some(Value::Bool(use_default)) => {
            if !use_default && kind == ItemType::ColorByValue {
                return Err(bad(cmd, "a Color by Value item has no position of its own"));
            }
            *use_default
        }
        Some(_) => return Err(bad(cmd, "`use_default_position` must be true or false")),
    };
    if let Some(v) = member(map, "tag") {
        let Value::String(tag) = v else { return Err(bad(cmd, "`tag` must be text")) };
        item.tag = checked(tag, "`tag`", MAX_VALUE_CHARS, cmd)?;
    }
    Ok(item)
}

/// The items `items` gives: an array of at most 32.
pub(super) fn items(value: &Value, default: Position, cmd: &str) -> Result<Vec<Item>> {
    let Value::Array(list) = value else { return Err(bad(cmd, "`items` must be an array of items")) };
    if list.len() > MAX_ITEMS {
        return Err(bad(cmd, format!("a data graphic holds at most {MAX_ITEMS} items")));
    }
    list.iter()
        .enumerate()
        .map(|(n, v)| {
            item(v, default, cmd).map_err(|e| match e {
                EngineError::BadParams { cmd, msg } => EngineError::BadParams { cmd, msg: format!("item {}: {msg}", n + 1) },
                other => other,
            })
        })
        .collect()
}

fn operand_json(operand: &Operand) -> Value {
    json!({"kind": operand.kind.word(), "value": operand.text})
}

fn rule_json(rule: &Rule) -> Value {
    let mut out = json!({"operator": rule.operator.word()});
    if rule.operator.operands() > 0 {
        let mut operands = vec![rule.first.as_ref().map_or(Value::Null, operand_json)];
        if rule.operator.operands() > 1 {
            operands.push(rule.second.as_ref().map_or(Value::Null, operand_json));
        }
        out["operands"] = Value::Array(operands);
    }
    out
}

fn assignment_json(assignment: &Assignment) -> Value {
    let mut out = match &assignment.matches {
        Matches::Value(value) => json!({"value": value}),
        Matches::Range { from, to } => json!({"from": from, "to": to}),
    };
    out["fill"] = if assignment.fill.is_empty() { Value::Null } else { json!(assignment.fill) };
    out["text_color"] = json!(assignment.text_color.as_deref().unwrap_or("default"));
    out
}

/// An item as [`item`] reads it.
pub(super) fn item_json(item: &Item) -> Value {
    let mut out = json!({
        "type": item.kind.word(),
        "field": item.field,
        "use_default_position": item.use_default_position,
        "tag": item.tag,
    });
    if item.kind == ItemType::ColorByValue {
        out["coloring_method"] = json!(item.coloring.word());
        out["assignments"] = Value::Array(item.assignments.iter().map(assignment_json).collect());
        out["other_assignments"] = Value::Array(item.other_assignments.iter().map(assignment_json).collect());
        return out;
    }
    out["style"] = json!(item.style);
    out["details"] = Value::Object(item.details.iter().map(|(n, v)| (n.clone(), Value::String(v.clone()))).collect());
    out["horizontal"] = json!(item.position.horizontal.value());
    out["vertical"] = json!(item.position.vertical.value());
    if item.kind == ItemType::IconSet {
        out["rules"] = Value::Array(item.rules.iter().map(rule_json).collect());
    }
    out
}

/// A definition: `{name, hidden, show_border, hides_text, default_position, items}`.
pub(super) fn definition_json(definition: &Definition) -> Value {
    json!({
        "name": definition.name,
        "hidden": definition.hidden,
        "show_border": definition.show_border,
        "hides_text": definition.hides_text,
        "default_position": {
            "horizontal": definition.default_position.horizontal.value(),
            "vertical": definition.default_position.vertical.value(),
        },
        "items": definition.items.iter().map(item_json).collect::<Vec<_>>(),
    })
}
