use volun_core::CellId;
use wasm_bindgen::prelude::*;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = BigInt, catch)]
    fn to_big_int(value: &JsValue) -> Result<JsValue, JsValue>;
}

pub(crate) fn whole(value: &JsValue) -> Option<u64> {
    let exact = value
        .as_f64()
        .map_or_else(|| value.is_bigint(), |number| number <= MAX_SAFE_INTEGER);
    if !exact {
        return None;
    }
    u64::try_from(to_big_int(value).ok()?).ok()
}

pub(crate) fn whole_32(value: &JsValue) -> Option<u32> {
    whole(value).and_then(|value| u32::try_from(value).ok())
}

pub(crate) fn cell(value: &JsValue) -> Option<CellId> {
    whole_32(value).map(CellId::new)
}
