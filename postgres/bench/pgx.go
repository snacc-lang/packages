// The same work as `main.sn`, with pgx.
package main

import (
	"bytes"
	"context"
	"fmt"
	"os"
	"strconv"
	"time"

	"github.com/jackc/pgx/v5"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func main() {
	ctx := context.Background()
	mode := "disable"
	if os.Args[3] == "tls" {
		mode = "verify-full&sslrootcert=" + os.Args[2] + "/ca.pem"
	}
	url := "postgres://ann:correct%20horse@localhost:" + os.Args[1] + "/shop?sslmode=" + mode

	at := time.Now()
	took := func(name string) {
		fmt.Println(name, time.Since(at).Milliseconds())
	}
	for i := 0; i < 20; i++ {
		c, err := pgx.Connect(ctx, url)
		check(err)
		check(c.Close(ctx))
	}
	took("connect x20")
	db, err := pgx.Connect(ctx, url)
	check(err)
	_, err = db.Exec(ctx, "drop table if exists bench; create table bench(id int8, name text, score float8)")
	check(err)

	at = time.Now()
	for i := 0; i < 10_000; i++ {
		_, err := db.Exec(ctx, "insert into bench values ($1, $2, $3)", i, "name", 1.5)
		check(err)
	}
	took("insert x10k")

	at = time.Now()
	batch := &pgx.Batch{}
	for i := 0; i < 100_000; i++ {
		batch.Queue("insert into bench values ($1, $2, $3)", i, "name", 1.5)
	}
	check(db.SendBatch(ctx, batch).Close())
	took("pipelined-insert x100k")

	at = time.Now()
	for i := int64(0); i < 10_000; i++ {
		var got int64
		check(db.QueryRow(ctx, "select $1::int8 + 1", i).Scan(&got))
		if got != i+1 {
			panic("wrong")
		}
	}
	took("query x10k")

	at = time.Now()
	for n := 0; n < 10; n++ {
		batch := &pgx.Batch{}
		for i := int64(0); i < 10_000; i++ {
			batch.Queue("select $1::int8 + 1", i)
		}
		results := db.SendBatch(ctx, batch)
		for i := int64(0); i < 10_000; i++ {
			var got int64
			check(results.QueryRow().Scan(&got))
			if got != i+1 {
				panic("wrong")
			}
		}
		check(results.Close())
	}
	took("pipelined-query x100k")

	type row struct {
		ID    int64
		Name  string
		Score float64
	}
	query := "select g::int8, 'a name of some length', g * 0.5::float8 from generate_series(1, 1000000) g"
	at = time.Now()
	for n := 0; n < 3; n++ {
		rows, err := db.Query(ctx, query)
		check(err)
		all, err := pgx.CollectRows(rows, pgx.RowToStructByPos[row])
		check(err)
		if len(all) != 1_000_000 {
			panic("wrong")
		}
	}
	took("select-all 3x1M")

	at = time.Now()
	for n := 0; n < 3; n++ {
		rows, err := db.Query(ctx, query)
		check(err)
		sum := int64(0)
		for rows.Next() {
			var r row
			check(rows.Scan(&r.ID, &r.Name, &r.Score))
			sum += r.ID
		}
		check(rows.Err())
		if sum != 500_000_500_000 {
			panic("wrong")
		}
	}
	took("select-stream 3x1M")

	var lines []byte
	for i := 0; i < 1_000_000; i++ {
		lines = strconv.AppendInt(lines, int64(i), 10)
		lines = append(lines, "\tname\t1.5\n"...)
	}
	at = time.Now()
	_, err = db.PgConn().CopyFrom(ctx, bytes.NewReader(lines), "copy bench from stdin")
	check(err)
	took("copy-in 1M")
}
