use volun_core::{CellId, Percent, Seed};
use wasm_bindgen::prelude::*;

use crate::number;

#[wasm_bindgen(typescript_custom_section)]
const GENERATE_OPTIONS: &str = r"
/** What decides the maze, besides its size and its algorithm. */
export interface GenerateOptions {
  /** A whole number from 0. Above `Number.MAX_SAFE_INTEGER` it must be a bigint. */
  seed: number | bigint;
  /** The percent of dead ends that become loops, from 0 to 100. Without it, 0. */
  braid?: number;
}

/** What decides a random choice. */
export interface SeedOptions {
  /** A whole number from 0, as the one of `GenerateOptions`. */
  seed: number | bigint;
}

/** Where a path begins and ends, as places in the buffer of the walls. */
export interface WallsOptions {
  /** Without it, the first cell. */
  entry?: number;
  /** Without it, the last cell. */
  exit?: number;
}
";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Reflect, js_name = get, catch)]
    fn property(object: &JsValue, name: &str) -> Result<JsValue, JsValue>;
}

pub(crate) fn whole(options: &JsValue, name: &str) -> Result<u64, JsError> {
    number::whole(&get(options, name))
        .ok_or_else(|| wrong(name, "a whole number from 0, of 64 bits at most"))
}

pub(crate) fn whole_32(options: &JsValue, name: &str) -> Result<u32, JsError> {
    number::whole_32(&get(options, name))
        .ok_or_else(|| wrong(name, "a whole number from 0, of 32 bits at most"))
}

pub(crate) fn seed(options: &JsValue, name: &str) -> Result<Seed, JsError> {
    if get(options, name).is_undefined() {
        return Ok(Seed::new(0));
    }
    whole(options, name).map(Seed::new)
}

pub(crate) fn percent(options: &JsValue, name: &str) -> Result<Percent, JsError> {
    let value = get(options, name);
    if value.is_undefined() {
        return Ok(Percent::NONE);
    }
    number::whole(&value)
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| *value <= Percent::ALL.value())
        .map(Percent::new)
        .ok_or_else(|| wrong(name, "a whole number from 0 to 100"))
}

pub(crate) fn flag(options: &JsValue, name: &str) -> Result<bool, JsError> {
    let value = get(options, name);
    if value.is_undefined() {
        return Ok(false);
    }
    value.as_bool().ok_or_else(|| wrong(name, "true or false"))
}

pub(crate) fn cell(options: &JsValue, name: &str) -> Result<Option<CellId>, JsError> {
    let value = get(options, name);
    if value.is_undefined() {
        return Ok(None);
    }
    number::cell(&value)
        .map(Some)
        .ok_or_else(|| wrong(name, "the place of a cell in the buffer of the walls"))
}

pub(crate) fn wall(options: &JsValue, name: &str) -> Result<Option<(CellId, CellId)>, JsError> {
    let value = get(options, name);
    if value.is_undefined() {
        return Ok(None);
    }
    let cell = |place| number::cell(&get(&value, place));
    let is_pair = get(&value, "length").as_f64() == Some(2.0);
    cell("0")
        .zip(cell("1"))
        .filter(|_| is_pair)
        .map(Some)
        .ok_or_else(|| wrong(name, "the two cells of a wall"))
}

pub(crate) fn choice<T: Copy>(
    options: &JsValue,
    name: &str,
    choices: &[(&str, T)],
) -> Result<T, JsError> {
    let value = get(options, name).as_string();
    choices
        .iter()
        .find(|(choice, _)| value.as_deref() == Some(*choice))
        .map(|(_, choice)| *choice)
        .ok_or_else(|| {
            let names: Vec<_> = choices.iter().map(|(choice, _)| *choice).collect();
            wrong(name, &format!("one of: {}", names.join(", ")))
        })
}

fn get(options: &JsValue, name: &str) -> JsValue {
    property(options, name).unwrap_or(JsValue::UNDEFINED)
}

fn wrong(name: &str, expected: &str) -> JsError {
    JsError::new(&format!("the option \"{name}\" must be {expected}"))
}
