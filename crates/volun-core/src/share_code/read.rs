use std::str::FromStr;

use super::{Algorithm, GENERATION, ShareCode, ShareCodeError};
use crate::{GridKind, GridSize, Percent, Seed};

const ECHO_LIMIT: usize = 32;

impl FromStr for ShareCode {
    type Err = ShareCodeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.to_ascii_lowercase();
        let rest = text.strip_prefix("vf").ok_or(ShareCodeError::NotACode)?;
        let (generation, body) = rest.split_once('-').ok_or(ShareCodeError::NotACode)?;
        if generation.is_empty() || !generation.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ShareCodeError::NotACode);
        }
        if generation != GENERATION.to_string() {
            return Err(ShareCodeError::UnsupportedGeneration(echo(generation)));
        }
        let (body, braid) = match body.rsplit_once('-') {
            Some((head, tail)) if is_braid(tail) => (head, read_braid(tail)?),
            _ => (body, Percent::NONE),
        };
        let (body, seed) = body
            .rsplit_once('-')
            .ok_or_else(|| ShareCodeError::BadSeed(echo(body)))?;
        let seed = number(seed).ok_or_else(|| ShareCodeError::BadSeed(echo(seed)))?;
        let (head, size) = body
            .rsplit_once('-')
            .ok_or_else(|| ShareCodeError::BadSize(echo(body)))?;
        let (name, grid) = split_grid(head);
        let size = read_size(size, grid).ok_or_else(|| ShareCodeError::BadSize(echo(size)))?;
        let algorithm = Algorithm::from_name(name)
            .ok_or_else(|| ShareCodeError::UnknownAlgorithm(echo(name)))?;
        Self::on(grid, size, algorithm, Seed::new(seed), braid)
    }
}

fn split_grid(head: &str) -> (&str, GridKind) {
    head.rsplit_once('-')
        .and_then(|(name, grid)| Some((name, GridKind::from_name(grid)?)))
        .unwrap_or((head, GridKind::Square))
}

fn read_size(text: &str, grid: GridKind) -> Option<GridSize> {
    if grid == GridKind::Polar {
        return number(text).map(GridSize::Rings);
    }
    let (width, height) = text.split_once('x')?;
    Some(GridSize::Rectangle {
        width: number(width)?,
        height: number(height)?,
    })
}

fn echo(text: &str) -> String {
    let mut shown: String = text.chars().take(ECHO_LIMIT).collect();
    if shown.len() < text.len() {
        shown.push_str("...");
    }
    shown
}

fn number<T: FromStr>(text: &str) -> Option<T> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn is_braid(segment: &str) -> bool {
    segment
        .strip_prefix('b')
        .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
}

fn read_braid(segment: &str) -> Result<Percent, ShareCodeError> {
    segment
        .strip_prefix('b')
        .and_then(number::<u8>)
        .filter(|value| *value <= 100)
        .map(Percent::new)
        .ok_or_else(|| ShareCodeError::BadBraid(echo(segment)))
}
