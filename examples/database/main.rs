use rusqlite::{params, Connection, Result};

#[derive(Debug)]
struct User {
    id: i64,
    name: String,
    email: String,
}

fn main() -> Result<()> {
    let mut connection = Connection::open_in_memory()?;

    connection.execute(
        "CREATE TABLE users (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL UNIQUE
        )",
        [],
    )?;

    let transaction = connection.transaction()?;
    transaction.execute(
        "INSERT INTO users (name, email) VALUES (?1, ?2)",
        params!("김민수", "minsu@example.com"),
    )?;
    transaction.execute(
        "INSERT INTO users (name, email) VALUES (?1, ?2)",
        params!("이서연", "seoyeon@example.com"),
    )?;
    transaction.commit()?;

    {
        let mut statement =
            connection.prepare("SELECT id, name, email FROM users ORDER BY id")?;
        let users = statement.query_map([], |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
            })
        })?;

        println!("사용자 목록:");
        for user in users {
            let user = user?;
            println!("{} | {} | {}", user.id, user.name, user.email);
        }
    }

    connection.execute(
        "UPDATE users SET email = ?1 WHERE name = ?2",
        params!("minsu.new@example.com", "김민수"),
    )?;

    let updated: String = connection.query_row(
        "SELECT email FROM users WHERE name = ?1",
        params!("김민수"),
        |row| row.get(0),
    )?;
    println!("수정된 이메일: {updated}");

    let deleted = connection.execute(
        "DELETE FROM users WHERE name = ?1",
        params!("이서연"),
    )?;
    println!("삭제된 사용자 수: {deleted}");

    let count: i64 =
        connection.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))?;
    println!("남은 사용자 수: {count}");

    Ok(())
}
