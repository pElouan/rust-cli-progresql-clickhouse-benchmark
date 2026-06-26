# Log storage benchmark: PostgreSQL vs ClickHouse

A hands-on capstone project. You ingest 10 million synthetic log rows into a row-oriented database (PostgreSQL) and a columnar database (ClickHouse), run the same analytical workload against each, measure it, and write an evidence-based recommendation: **which store should we use for lots of logs and analytics?**

This project is the practical proof of what the [Data fundamentals journey](https://github.com/stratorys/onboarding) introduced in Tasks 11 and 12 - "columnar for analytics, row-oriented for point lookups." There you asserted it from a lookup table. Here you measure it yourself and learn how benchmarks are actually run.

**After this project you can:**
- Stand up PostgreSQL and ClickHouse side by side and load the same dataset into both.
- Define the metrics that matter for a storage decision - latency, throughput, on-disk size, compression ratio.
- Run a fair benchmark - repeated runs, medians, cold vs warm cache, reading the query plan.
- Read `EXPLAIN` output and connect a number to the reason behind it.
- Justify a storage choice with data instead of opinion.

**This project does not cover:** distributed clusters, replication, production tuning, or going beyond a single laptop.

## Prerequisites

- Finished the Data fundamentals journey (SQL, `GROUP BY`, Docker).
- Docker installed and running.
- Roughly 3 GB of free disk for the two datasets.

> Versions matter for reproducibility. This project pins **PostgreSQL 18** and **ClickHouse 26** (or newer). The SQL below is verified against `postgres:18` and `clickhouse/clickhouse-server:26.5`.

## The question

You have a high-volume log stream and a team that wants to run analytics on it - counts by level, error rates over time, latency percentiles per endpoint. Two candidate stores:

- **PostgreSQL** - row-oriented. Stores all columns of a row together.
- **ClickHouse** - columnar. Stores all values of one column together.

By the end you will have numbers that tell you when each one wins.

---

## Setup: run both engines

Start PostgreSQL:

```bash
docker run -d --name pg-bench -e POSTGRES_PASSWORD=bench -e POSTGRES_DB=logs -p 5432:5432 postgres:18
```

Start ClickHouse:

```bash
docker run -d --name ch-bench -p 8123:8123 -p 9000:9000 clickhouse/clickhouse-server:26.5
```

Open a PostgreSQL shell (keep it in its own terminal):

```bash
docker exec -it pg-bench psql -U postgres logs
```

Open a ClickHouse shell (in another terminal):

```bash
docker exec -it ch-bench clickhouse-client
```

Turn on query timing in PostgreSQL - run this once inside `psql`:

```sql
\timing on
```

> The ClickHouse client prints elapsed time and rows read after every query automatically, so there is nothing to enable.

---

## Task 1: Create the schemas

Both tables hold the same log shape: an id, a timestamp, a level, the service and endpoint that produced the line, an HTTP-style status, a duration in milliseconds, and a message.

**PostgreSQL** - run inside `psql`:

```sql
CREATE TABLE logs (
    id          BIGINT      NOT NULL,
    ts          TIMESTAMP   NOT NULL,
    level       TEXT        NOT NULL,
    service     TEXT        NOT NULL,
    endpoint    TEXT        NOT NULL,
    status_code INT         NOT NULL,
    duration_ms INT         NOT NULL,
    message     TEXT        NOT NULL
);
```

**ClickHouse** - run inside `clickhouse-client`. The `MergeTree` engine is the columnar workhorse; `ORDER BY` defines how rows are sorted on disk, which is what makes range scans and aggregations fast.

```sql
CREATE TABLE logs (
    id          UInt64,
    ts          DateTime,
    level       String,
    service     String,
    endpoint    String,
    status_code UInt16,
    duration_ms UInt32,
    message     String
) ENGINE = MergeTree
ORDER BY (service, ts);
```

> Notice ClickHouse has no index on `id`. That is deliberate - it lets Task 4 show what a columnar store does when asked for a single row by a non-sorted column.

---

## Task 2: Generate 10 million rows

Both engines can generate the data in-database, so you need no external tooling.

**PostgreSQL** - this insert may take up to a minute:

```sql
INSERT INTO logs (id, ts, level, service, endpoint, status_code, duration_ms, message)
SELECT
    g,
    now() - (g * interval '1 second'),
    (ARRAY['INFO','INFO','WARN','ERROR','DEBUG'])[1 + (g % 5)],
    (ARRAY['api','auth','worker','db'])[1 + (g % 4)],
    (ARRAY['/login','/export','/query','/health'])[1 + (g % 4)],
    (ARRAY[200,200,404,500])[1 + (g % 4)],
    (g % 1000),
    'log message ' || g
FROM generate_series(1, 10000000) g;
```

**ClickHouse**:

```sql
INSERT INTO logs
SELECT
    number AS id,
    now() - number,
    ['INFO','INFO','WARN','ERROR','DEBUG'][1 + (number % 5)],
    ['api','auth','worker','db'][1 + (number % 4)],
    ['/login','/export','/query','/health'][1 + (number % 4)],
    [200,200,404,500][1 + (number % 4)],
    (number % 1000),
    concat('log message ', toString(number))
FROM numbers(10000000);
```

Sanity check on both - each should return `10000000`:

```sql
SELECT count(*) FROM logs;
```

> **Record this:** how long did each ingest take? That is your first metric - **ingestion throughput** (rows per second). The PostgreSQL `INSERT` prints its time because you enabled `\timing`; ClickHouse prints elapsed automatically.

---

## Task 3: Measure storage size and compression

This is where columnar storage shows its first big advantage.

**PostgreSQL:**

```sql
SELECT pg_size_pretty(pg_total_relation_size('logs')) AS total_size;
```

**ClickHouse** - let parts merge first, then read the real on-disk figures from `system.parts`:

```sql
OPTIMIZE TABLE logs FINAL;
```

```sql
SELECT
    formatReadableSize(sum(bytes_on_disk))            AS on_disk,
    formatReadableSize(sum(data_uncompressed_bytes))  AS uncompressed,
    round(sum(data_compressed_bytes)
        / sum(data_uncompressed_bytes), 3)            AS compression_ratio
FROM system.parts
WHERE table = 'logs' AND active;
```

> **Expected direction:** ClickHouse on disk should be a small fraction of PostgreSQL's, because storing one column's values together compresses far better than storing whole rows. **Record both sizes and the compression ratio.** Even at 10k rows during development this gap is already visible; at 10M it is dramatic.

---

## Task 4: Benchmark a point lookup (fetch one row)

Find a single log line by its id. Run it on both.

```sql
SELECT id, level, service, endpoint FROM logs WHERE id = 5000000;
```

Now add an index in **PostgreSQL** and run the same query again:

```sql
CREATE INDEX idx_logs_id ON logs (id);
```

> **Expected direction:** with the index, PostgreSQL answers in well under a millisecond - it jumps straight to the row. ClickHouse must scan because `id` is not its sort key, so it reads far more data (watch the "rows read" the client prints). **Record latency for: ClickHouse, PostgreSQL without index, PostgreSQL with index.** This is the case row stores are built for.

---

## Task 5: Benchmark the analytical workload

These are the queries your analytics team actually runs - they scan many rows but touch few columns. Run each on both engines.

**Count per level:**

```sql
SELECT level, count(*) AS n FROM logs GROUP BY level ORDER BY n DESC;
```

**Errors per hour** - PostgreSQL:

```sql
SELECT date_trunc('hour', ts) AS hour, count(*) AS errors
FROM logs WHERE level = 'ERROR'
GROUP BY hour ORDER BY hour;
```

**Errors per hour** - ClickHouse:

```sql
SELECT toStartOfHour(ts) AS hour, count(*) AS errors
FROM logs WHERE level = 'ERROR'
GROUP BY hour ORDER BY hour;
```

**p95 latency per endpoint** - PostgreSQL:

```sql
SELECT endpoint,
       round(avg(duration_ms)) AS avg_ms,
       percentile_cont(0.95) WITHIN GROUP (ORDER BY duration_ms) AS p95_ms
FROM logs GROUP BY endpoint ORDER BY p95_ms DESC;
```

**p95 latency per endpoint** - ClickHouse:

```sql
SELECT endpoint,
       round(avg(duration_ms)) AS avg_ms,
       quantile(0.95)(duration_ms) AS p95_ms
FROM logs GROUP BY endpoint ORDER BY p95_ms DESC;
```

> **Method - do this for every query in this task:** run it 5 times. Throw away the first run (cold). Take the **median** of the rest, not the average - one slow run should not skew your number. Record p50 if you want to be precise.
>
> **Expected direction:** ClickHouse should win these clearly and the gap should widen with how much data is scanned. It only reads the columns each query names; PostgreSQL reads whole rows off disk. **Record each query's latency on both engines and compute the ratio.**

---

## Task 6: Benchmark the write path

Insert a single new row on each engine and note the latency:

```sql
INSERT INTO logs VALUES (10000001, now(), 'INFO', 'api', '/login', 200, 42, 'single insert');
```

> **Expected direction:** PostgreSQL handles a single-row insert comfortably. ClickHouse is built for large batched inserts, not one row at a time - frequent tiny inserts create many small parts it then has to merge. **Record the insert latency on both,** and note this as a real operational cost, not just a number.

---

## Task 7: Read the query plan

A number without a reason is not a benchmark result. Look at *why* each engine behaves as it does.

**PostgreSQL** - run on the point lookup and on one aggregation:

```sql
EXPLAIN ANALYZE SELECT id FROM logs WHERE id = 5000000;
```

```sql
EXPLAIN ANALYZE SELECT level, count(*) FROM logs GROUP BY level;
```

**ClickHouse:**

```sql
EXPLAIN SELECT level, count(*) FROM logs GROUP BY level;
```

> **Record what you see:** does PostgreSQL use an `Index Scan` or a `Seq Scan`? How many rows does ClickHouse report reading versus the 10 million in the table? Connect each latency from Tasks 4-5 to its plan.

---

## Task 8: Cold cache vs warm cache

The first time you run a query, data is read from disk. After that it is cached in memory and much faster. A fair benchmark reports both.

Restart both containers to clear caches:

```bash
docker restart pg-bench ch-bench
```

Reconnect, then run one aggregation from Task 5 **once** (that is your cold number) and again a few times (warm).

> **Record cold and warm latency separately** for at least one analytical query per engine. The difference tells you how much your result depends on memory, which matters when the real dataset is far larger than RAM.

---

## Record your results

Fill this table from your own runs. There are no "correct" numbers - they depend on your hardware. What matters is the **comparison** and that your method was fair.

| Metric | PostgreSQL 18 | ClickHouse 26 |
|--------|---------------|---------------|
| Ingest 10M rows (seconds) | | |
| On-disk size | | |
| Compression ratio | n/a | |
| Point lookup by id (ms) | | |
| Count per level (ms) | | |
| Errors per hour (ms) | | |
| p95 per endpoint (ms) | | |
| Single-row insert (ms) | | |
| Cold vs warm (one aggregation) | | |

## Write your recommendation

In two or three sentences, answer the original question using your numbers. A sound conclusion usually lands close to this - and now you can prove it:

```
Point lookups, frequent single-row writes, transactional integrity
    -> PostgreSQL (row-oriented)

Scan-heavy aggregations over huge, append-only datasets where few
columns are read and storage cost matters
    -> ClickHouse (columnar)
```

If your numbers disagree with this, that is interesting - check your method (cold runs, missing index, too-small dataset) and write down what you found.

---

## Exercise: automate the benchmark with a Rust CLI

You ran the benchmark by hand with a stopwatch. Now build the tool that does it for you. This is where the [Rust basics journey](https://github.com/stratorys/onboarding) pays off - everything you need (Cargo, structs, enums, `Result`/`?`, `HashMap`, tests) you already learned there.

This section gives you the specification only. There is no answer key - you write the code. Keep the containers from Setup running; you will point your tool at them.

**Goal:** a command-line program `logbench` that runs the analytical queries against both engines, times each one, and prints the comparison table for you.

### What it must do

1. A Cargo binary project named `logbench`.
2. Connect to **both** engines:
   - PostgreSQL on `localhost:5432` (user `postgres`, password `bench`, database `logs`).
   - ClickHouse over its HTTP interface on `localhost:8123` - you POST a SQL string and read the response body.
3. Hold the workload as data, not as copy-pasted strings. Each query has a name, a PostgreSQL form, and a ClickHouse form (they differ - `date_trunc` vs `toStartOfHour`, `percentile_cont` vs `quantile`). A struct or an enum is the natural fit.
4. For each query, on each engine: run it `N` times (default 5), discard the first run as cold, time each remaining run with `std::time::Instant`, and report the **median** in milliseconds.
5. Read `N` from a command-line argument. `std::env::args` is enough; a crate like `clap` is optional.
6. Print a table with: query name, PostgreSQL median ms, ClickHouse median ms, and the ratio between them.
7. Handle errors with `Result` and the `?` operator. **Do not use `unwrap` or `expect`** - that is the Stratorys rule from the Rust journey (Task 7). If one query fails, print the error and keep going; do not crash the whole run.
8. Write at least one unit test for your median function (Rust journey, Task 11).

> **Why no async?** The Rust journey did not cover `async`/`await`, and you do not need it here. The `postgres` crate is a blocking client, and you can talk to ClickHouse with a blocking HTTP client. Stay synchronous.

### Setup hints

Add dependencies with `cargo add` (as you did in the Rust journey, Task 10), for example:

```bash
cargo add postgres
```

```bash
cargo add ureq
```

`postgres` is the blocking PostgreSQL client. `ureq` is a blocking HTTP client for talking to the ClickHouse HTTP interface. You decide whether you also need `serde_json` to parse responses.

### Docs

- [Rust Book: building a command-line program](https://doc.rust-lang.org/book/ch12-00-an-io-project.html)
- [std::env](https://doc.rust-lang.org/std/env/index.html)
- [std::time::Instant](https://doc.rust-lang.org/std/time/struct.Instant.html)
- [`postgres` crate](https://docs.rs/postgres)
- [`ureq` crate](https://docs.rs/ureq)
- [ClickHouse HTTP interface](https://clickhouse.com/docs/interfaces/http)

### Expected behaviour

The numbers are yours; the shape is the specification.

```
> cargo run -- --runs 5
query              pg_ms    ch_ms    ratio
count_per_level    ...      ...      ...
errors_per_hour    ...      ...      ...
p95_per_endpoint   ...      ...      ...
point_lookup       ...      ...      ...
```

Your tool's numbers should agree with what you measured by hand in Tasks 4 and 5. If they do not, one of the two methods is wrong - find out which.

### Stretch goals

- Add an `--engine pg|ch` flag to benchmark just one.
- Report p50 and p95 across the runs, not only the median.
- Print the rows-read figure ClickHouse returns so the tool explains *why*, not just *how fast*.
- Write the table out as CSV so you can diff runs over time.

---

## Cleanup

```bash
docker rm -f pg-bench ch-bench
```

## Where to go deeper

- [PostgreSQL: EXPLAIN](https://www.postgresql.org/docs/current/sql-explain.html)
- [PostgreSQL: indexes](https://www.postgresql.org/docs/current/indexes.html)
- [ClickHouse: MergeTree engine](https://clickhouse.com/docs/engines/table-engines/mergetree-family/mergetree)
- [ClickHouse: system.parts](https://clickhouse.com/docs/operations/system-tables/parts)
- [Column-oriented DBMS](https://en.wikipedia.org/wiki/Column-oriented_DBMS)
