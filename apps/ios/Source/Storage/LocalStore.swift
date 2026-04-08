import Foundation
import SQLite3

/// Thin Swift wrapper around the SQLite database for the local accounting store.
/// All heavy business logic is delegated to the Rust core via FFI.
final class LocalStore {

    private var db: OpaquePointer?
    private let dbPath: String

    init(path: String? = nil) {
        if let path {
            dbPath = path
        } else {
            let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first!
            dbPath = docs.appendingPathComponent("accounting.sqlite3").path
        }
    }

    /// Open (or create) the database and apply the Rust-defined schema.
    func open() throws {
        guard sqlite3_open(dbPath, &db) == SQLITE_OK else {
            throw LocalStoreError.openFailed(String(cString: sqlite3_errmsg(db)))
        }
        // Schema is managed by the Rust core via FFI; here we apply WAL mode for
        // better concurrent read performance on iOS.
        try execute("PRAGMA journal_mode=WAL;")
        try execute("PRAGMA foreign_keys=ON;")
    }

    func close() {
        if db != nil { sqlite3_close(db); db = nil }
    }

    // MARK: - Low-level helpers

    func execute(_ sql: String) throws {
        var errMsg: UnsafeMutablePointer<CChar>?
        let rc = sqlite3_exec(db, sql, nil, nil, &errMsg)
        if rc != SQLITE_OK {
            let msg = errMsg.map { String(cString: $0) } ?? "unknown error"
            sqlite3_free(errMsg)
            throw LocalStoreError.executeFailed(msg)
        }
    }

    enum LocalStoreError: Error {
        case openFailed(String)
        case executeFailed(String)
        case notOpen
    }
}
