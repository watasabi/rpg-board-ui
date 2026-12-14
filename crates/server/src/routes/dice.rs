//! Rolagem avulsa de fórmula (não grava no chat).

use axum::Json;
use rpg_rules::expr::RollResult;
use serde::Deserialize;

use crate::auth::AuthUser;
use crate::error::{ApiJson, AppError};
use crate::sheet::{invalid, roll_formula};

const MAX_FORMULA_LEN: usize = 100;

#[derive(Deserialize)]
pub struct FormulaBody {
    formula: String,
}

/// `POST /api/dice {formula}`.
pub async fn roll(
    _user: AuthUser,
    ApiJson(body): ApiJson<FormulaBody>,
) -> Result<Json<RollResult>, AppError> {
    if body.formula.trim().is_empty() || body.formula.len() > MAX_FORMULA_LEN {
        return Err(invalid("formula", "fórmula vazia ou longa demais"));
    }
    let result = roll_formula(&body.formula).map_err(|e| invalid("formula", &e.to_string()))?;
    Ok(Json(result))
}
