// The same work as main.sn, with go-redis.
package main

import (
	"context"
	"fmt"
	"os"
	"strings"
	"sync"
	"time"

	"github.com/redis/go-redis/v9"
)

var ctx = context.Background()

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func singles(db *redis.Conn, value string, rounds int) {
	for i := 0; i < rounds; i++ {
		key := fmt.Sprintf("bench:%d", i%1000)
		check(db.Set(ctx, key, value, 0).Err())
		check(db.Get(ctx, key).Err())
	}
}

func piped(db *redis.Conn, value string, rounds int) {
	for batch := 0; batch < rounds/100; batch++ {
		pipe := db.Pipeline()
		gets := make([]*redis.StringCmd, 0, 50)
		for i := 0; i < 100; i++ {
			key := fmt.Sprintf("bench:%d", (batch+i)%1000)
			if i%2 == 0 {
				pipe.Set(ctx, key, value, 0)
			} else {
				gets = append(gets, pipe.Get(ctx, key))
			}
		}
		_, err := pipe.Exec(ctx)
		check(err)
		for _, get := range gets {
			check(get.Err())
		}
	}
}

func many(pool *redis.Client, value string, rounds int) {
	var wait sync.WaitGroup
	for who := 0; who < 50; who++ {
		wait.Add(1)
		go func() {
			defer wait.Done()
			for i := 0; i < rounds/50; i++ {
				key := fmt.Sprintf("bench:%d:%d", who, i%100)
				check(pool.Set(ctx, key, value, 0).Err())
				check(pool.Get(ctx, key).Err())
			}
		}()
	}
	wait.Wait()
}

func told(name string, from time.Time, commands int) {
	took := time.Since(from)
	fmt.Printf("%s %d ms, %d ns each\n", name, took.Milliseconds(), took.Nanoseconds()/int64(commands))
}

func main() {
	options, err := redis.ParseURL(os.Args[1])
	check(err)
	options.PoolSize = 50
	pool := redis.NewClient(options)
	db := pool.Conn()
	for _, size := range []int{16, 1024, 65536} {
		value := strings.Repeat("v", size)
		rounds := 50000
		if size > 10000 {
			rounds = 5000
		}
		from := time.Now()
		singles(db, value, rounds)
		told(fmt.Sprintf("single-%d", size), from, rounds*2)
		from = time.Now()
		piped(db, value, rounds*10)
		told(fmt.Sprintf("pipeline-%d", size), from, rounds*10)
		from = time.Now()
		many(pool, value, rounds*2)
		told(fmt.Sprintf("pool50-%d", size), from, rounds*4)
	}
}
