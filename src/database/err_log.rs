//==============================ERR-LOGGING fn==============================

// logs_conn
//     .execute(
//         "CREATE TABLE IF NOT EXISTS index_errors (
//             id INTEGER PRIMARY KEY,
//             path TEXT,
//             operation TEXT NOT NULL,
//             error TEXT NOT NULL,
//             occurred_at INTEGER NOT NULL
//     )"

use rusqlite::{Connection, params};
use std::path::Path;

  
pub fn err_log(
    log_conn: &Connection,
    err: &dyn std::error::Error,
    path: &Path,
    operation: &str,
    occured_at: i64,
    source_location: &str,
    func_name: &str,
    action_taken :&str
) {
    if let Err(error) = log_conn.execute(
        "INSERT INTO index_errors (path, operation, error, occurred_at, action_taken )VALUES (?1, ?2, ?3, ?4, ?5) ",
        params![path.to_str().unwrap(), operation, err.to_string(), occured_at, action_taken ],) 
    {
        eprintln!("[FATAL][ERR_LOG WRITE FAILED]{error}");
        std::process::exit(1);
    }
}
//==========================================================================