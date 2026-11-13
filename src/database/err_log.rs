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
  
pub fn err_log(
    log_conn: &Connection,
    err: &dyn std::error::Error,
    path: &Path,
    operation: &str,
    occured_at: i32,
) {
    if let Err(error) = log_conn.execute(
        "INSERT INTO index_errors (path, operation, error, occurred_at )VALUES (?1, ?2,?3, ?4) ",
        params![path.to_str(), operation, err.to_string(), occured_at],
    ) {}
}
//==========================================================================