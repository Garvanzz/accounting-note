using System;
using System.IO;
using Microsoft.Data.Sqlite;

namespace AccountingApp.Storage
{
    /// <summary>
    /// Thin C# wrapper around the SQLite database for local Windows storage.
    /// Heavy accounting logic is delegated to the Rust core via P/Invoke.
    /// </summary>
    public sealed class LocalStore : IDisposable
    {
        private SqliteConnection? _connection;
        private readonly string _dbPath;

        public LocalStore(string? dbPath = null)
        {
            _dbPath = dbPath ?? Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "AccountingApp",
                "accounting.sqlite3");
        }

        /// <summary>Open (or create) the database and enable WAL + foreign keys.</summary>
        public void Open()
        {
            Directory.CreateDirectory(Path.GetDirectoryName(_dbPath)!);
            var connStr = new SqliteConnectionStringBuilder
            {
                DataSource = _dbPath,
                Mode = SqliteOpenMode.ReadWriteCreate,
            }.ToString();

            _connection = new SqliteConnection(connStr);
            _connection.Open();

            Execute("PRAGMA journal_mode=WAL;");
            Execute("PRAGMA foreign_keys=ON;");
        }

        /// <summary>Execute a non-query SQL statement.</summary>
        public void Execute(string sql)
        {
            if (_connection is null) throw new InvalidOperationException("Database is not open.");
            using var cmd = _connection.CreateCommand();
            cmd.CommandText = sql;
            cmd.ExecuteNonQuery();
        }

        /// <summary>Return the underlying connection for use by repositories.</summary>
        public SqliteConnection Connection =>
            _connection ?? throw new InvalidOperationException("Database is not open.");

        public void Dispose() => _connection?.Dispose();
    }
}
