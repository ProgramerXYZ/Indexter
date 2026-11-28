// SQL schema definitions used when Indexter initializes its local databases.


pub const ENTRIES: &str = "CREATE TABLE IF NOT EXISTS entries(
            id INTEGER PRIMARY KEY,
            path TEXT NOT NULL UNIQUE,
            is_dir INTEGER CHECK (is_dir IN (0, 1)),
            size INTEGER,
            last_modified INTEGER
        )";

pub const INDEX_INFO: &str = "CREATE TABLE IF NOT EXISTS index_info(
            root_path TEXT NOT NULL
        )";

pub const INDEX_ERRORS: &str = "CREATE TABLE IF NOT EXISTS index_errors (
                id INTEGER PRIMARY KEY,
                path TEXT,
                operation TEXT NOT NULL,
                error TEXT NOT NULL,
                occurred_at INTEGER NOT NULL, 
                source_location TEXT, 
                func TEXT, 
                action_taken TEXT
                
        )";
