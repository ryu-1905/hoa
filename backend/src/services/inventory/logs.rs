use crate::{
    error::AppError, extractors::HouseholdContext, models::inventory::StockLogsResponse,
    repositories::inventory::logs,
};

pub async fn list_stock_logs(
    ctx: &HouseholdContext,
    limit: Option<i64>,
) -> Result<StockLogsResponse, AppError> {
    let safe_limit = limit.unwrap_or(50).clamp(1, 200);
    let list = logs::list_stock_logs(&ctx.pool, ctx.household.id, safe_limit).await?;
    Ok(StockLogsResponse {
        household: ctx.household.clone(),
        logs: list,
    })
}
