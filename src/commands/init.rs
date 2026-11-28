#![warn(dead_code)]
#![warn(unused_variables)]
#![warn(unused_imports)]

use indicatif::{ProgressBar, ProgressStyle, style};
use rusqlite::{Connection, Transaction, params};
use std::fs;
use std::io::Error;
use std::time::Duration;
use std::{error, path::Path};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::database::{err_log, schema};
use crate::database;
use crate::models::{self, index_status};
use crate::utils::terminal;

//====================================================================================//

fn index_dir(path: &Path,
    tx: &Transaction,
    pb: &ProgressBar, 
    logs_conn: &Connection,
    init_stat:&mut models::index_status::InitStatus
){
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries ,
        Err(_) => return, // Skip directories with permission issues
    };

    for entry in entries {



        if let Ok(entry) = entry {

            init_stat.total+=1 ;

            let path_m = entry.path();

            // READ META DATA
            let metadata = match entry.metadata() {
                Ok(metadata ) => metadata,
                Err(error_meta) => {
                    let occurred_at_meta = SystemTime::now()
                          .duration_since(UNIX_EPOCH)
                          .unwrap()
                          .as_secs() as i64;

                      database::err_log::err_log( logs_conn, 
                          &error_meta, &path_m, "READ METADATA", 
                          occurred_at_meta, "src/commands/init.rs", "index_dir", "[WARN] [SKIPPED]"
                      );

                      terminal::warn(
                          &pb,
                          format!(
                              "[WARN] [SKIPPING] FAILED TO READ METADATA '{}': {}",
                              path_m.display(),
                              error_meta
                          )
                      );

                      init_stat.skipped += 1;
                      continue;
                }

            };

            let size = metadata.len() as i64;

            let last_modified: i64 = match metadata.modified() {
                Ok(time) => match time.duration_since(std::time::UNIX_EPOCH) {
                    Ok(duration) => duration.as_secs() as i64,
                    Err(error) => {
                        eprintln!("Could not convert modification time: {}", error);
                        std::process::exit(1);  
                    }
                },
                Err(error_last_modified) => {
                    let occurred_at_last_modified = SystemTime::now()
                          .duration_since(UNIX_EPOCH)
                          .unwrap()
                          .as_secs() as i64;

                    database::err_log::err_log( logs_conn, 
                        &error_last_modified, &path_m, "RETRIVING LAST MODIFIIED", 
                        occurred_at_last_modified, "src/commands/init.rs", "index_dir", "[WARN] [SKIPPED]"
                    );

                    terminal::warn(&pb, format!("[WARN] [SKIPPING] FAILED TO READ LAST MODIFIED TIME  '{}': {}",
                        path_m.display(),
                        error_last_modified
                    )
                    );
                    
                    init_stat.skipped+=1;
                    continue;
                }
            };

            // This updates the {msg} token right next to the spinning wheel
            if let Some(path_str) = path_m.to_str() {
                pb.set_message(format!("Indexing: {}", path_str));
            }

            let path_dir = path_m.is_dir();

            
            //FILE LOGGING 
            if let Err(error_saving) = tx.execute(
                "INSERT INTO entries (path, is_dir, size, last_modified) VALUES (?1, ?2,?3, ?4)",
                params![
                    path.to_str().unwrap_or(""),
                    path_dir.clone() as i32,
                    size,
                    last_modified
                ],){
                    let occurred_at_save = SystemTime::now()
                          .duration_since(UNIX_EPOCH)
                          .unwrap()
                          .as_secs() as i64;
                    
                    database::err_log::err_log( logs_conn, 
                        &error_saving, &path_m, "SAVING ERR | not able to save the meta data and any thing else about the file  ", 
                        occurred_at_save, "src/commands/init.rs", "index_dir", "[FATAL] [STOPPED]"
                    );

                    terminal::error(&pb, format!("[FATAL] [STOPPED] FAILED TO SAVE THE DATA  '{}': {}",
                        path_m.display(),
                        error_saving
                        
                    ));
                    
                   
                    
                    
                   
                    
                    
            }

            // let _ = tx.execute(
            //     "INSERT OR IGNORE INTO entries (path, is_dir, size, last_modified) VALUES (?1, ?2,?3, ?4)",
            //     params![path_m.to_str().unwrap_or(""), path_dir.clone() as i32, size, last_modified  ]
            //     );

            if path_dir {
                index_dir(&path_m, tx, pb, logs_conn, init_stat);
            }
        }
    }
}

pub fn init(path: &Path) {
    fs::create_dir_all(".indexter").unwrap();

    // Create the loading spinner
    //declaration
    let mut indexed: usize = 0;
    let mut skipped: usize = 0;


    let mut  init_stats = models::index_status::InitStatus{
        total: 0,
        indexed: 0,
        skipped: 0,
        failed: 0
    };

    let pb = ProgressBar::new_spinner();
    pb.enable_steady_tick(Duration::from_millis(100));
    pb.set_style(
        ProgressStyle::with_template("{spinner:.green} {msg}")
            .unwrap()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"),
    );
    pb.set_message("Preparing database...");
    //loding spinner end

    let mut conn = Connection::open(".indexter/indexter.db").unwrap();
    let logs_conn = Connection::open(".indexter/indexter-logs.db").unwrap();

    conn.execute(schema::ENTRIES, []).unwrap();

    conn.execute(schema::INDEX_INFO, []).unwrap();

    logs_conn
        .execute(
            schema::INDEX_ERRORS,
            //occured_at is the line no or the range where the err-log was added at
            [],
        )
        .unwrap();

    conn.execute(
        "INSERT INTO index_info (root_path) VALUES (?1)",
        params![path.to_str().unwrap_or("")],
    )
    .unwrap();

    let tx = conn.transaction().unwrap();

    // Pass the spinner into the recursive walker to update the text inline
    index_dir(path, &tx, &pb, &logs_conn,  &mut init_stats);
    tx.commit().unwrap();

    // Clear everything out and display the final message on that line
    pb.finish_with_message("🎉 Indexing complete!");
}
