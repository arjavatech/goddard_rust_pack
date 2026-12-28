use goddard_backend::config::database::{get_db_pool, initialize_database};
use goddard_backend::dao::TaskDao;
use lambda_runtime::{service_fn, Error, LambdaEvent};
use serde::Serialize;

#[derive(Serialize)]
struct PromotionResult {
    promoted: usize,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    dotenv::dotenv().ok();
    initialize_database()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    lambda_runtime::run(service_fn(dispatch)).await
}

async fn dispatch(_event: LambdaEvent<serde_json::Value>) -> Result<PromotionResult, Error> {
    let pool = get_db_pool().clone();
    let task_dao = TaskDao::new(pool);
    let promoted = task_dao
        .promote_scheduled_tasks()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    println!("[TaskPromotionWorker] promoted={}", promoted);
    Ok(PromotionResult { promoted })
}
