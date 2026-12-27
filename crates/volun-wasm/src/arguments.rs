use volun_core::CellId;
use wasm_bindgen::prelude::*;

use crate::number;

pub(crate) fn pairs(cells: &[u32]) -> Result<impl Iterator<Item = (CellId, CellId)>, JsError> {
    let (pairs, rest) = cells.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(JsError::new("the walls must be pairs of cells"));
    }
    Ok(pairs.iter().map(|&[a, b]| (CellId::new(a), CellId::new(b))))
}

pub(crate) fn cell(value: &JsValue) -> Result<CellId, JsError> {
    number::cell(value)
        .ok_or_else(|| JsError::new("a cell must be its place in the buffer of the walls"))
}

pub(crate) fn side(value: &JsValue) -> Result<u32, JsError> {
    number::whole_32(value)
        .ok_or_else(|| JsError::new("a side of the grid must be a whole number of 32 bits"))
}
