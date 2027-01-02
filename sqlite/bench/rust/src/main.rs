//! The work of `../../main.sn`. It links the SQLite of the system: where that has no
//! `libsqlite3.so`, `SQLITE3_LIB_DIR` names a directory with such a link.

use rusqlite::Connection;
use std::hint::black_box;

const COUNT: i64 = 10_000;

struct Row {
    _id: i64,
    _name: String,
    _score: f64,
    _seen: Option<i64>,
}

fn insert(db: &Connection) {
    let tx = db.unchecked_transaction().expect("a transaction");
    for i in 0..COUNT {
        let seen = (i % 2 == 0).then_some(i * 100_000);
        db.prepare_cached("insert into item values(?, ?, ?, ?)")
            .expect("a statement")
            .execute((i, "item number", i as f64 + 0.5, seen))
            .expect("a row");
    }
    tx.commit().expect("it commits");
}

fn main() {
    let mut bench = peer::Bench::from_args();
    let db = Connection::open_in_memory().expect("a database");
    db.execute_batch("create table item(id integer primary key, name text not null, score real, seen int)")
        .expect("a table");
    insert(&db);
    bench.case("insert.10k", "rusqlite", || {
        db.execute_batch("delete from item").expect("it is empty");
        insert(&db);
        COUNT
    });
    bench.case("all.records", "rusqlite", || {
        let mut statement = db.prepare_cached("select * from item").expect("a statement");
        let rows: Vec<Row> = statement
            .query_map((), |row| {
                Ok(Row { _id: row.get(0)?, _name: row.get(1)?, _score: row.get(2)?, _seen: row.get(3)? })
            })
            .expect("it runs")
            .collect::<Result<_, _>>()
            .expect("rows");
        black_box(rows).len() as i64
    });
    bench.case("all.ints", "rusqlite", || {
        let mut statement = db.prepare_cached("select id from item").expect("a statement");
        let rows: Vec<i64> = statement
            .query_map((), |row| row.get(0))
            .expect("it runs")
            .collect::<Result<_, _>>()
            .expect("rows");
        black_box(rows).len() as i64
    });
    bench.case("rows.tuples", "rusqlite", || {
        let mut statement = db.prepare_cached("select id, name, score from item").expect("a statement");
        let mut rows = statement.query(()).expect("it runs");
        let mut sum = 0;
        while let Some(row) = rows.next().expect("a row") {
            sum += row.get::<_, i64>(0).expect("an id");
            black_box(row.get::<_, String>(1).expect("a name"));
            black_box(row.get::<_, f64>(2).expect("a score"));
        }
        sum
    });
    bench.case("one.10k", "rusqlite", || {
        (0..COUNT)
            .map(|i| {
                db.prepare_cached("select id from item where id = ?")
                    .expect("a statement")
                    .query_row((i,), |row| row.get::<_, i64>(0))
                    .expect("the row")
            })
            .sum()
    });
    bench.print();
}
