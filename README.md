
# Automated PostgreSQL vs ClickHouse Benchmark

## Overview 
This is a CLI-tool made to automatically compare (and store the results of) benchmarks between a PostgreSQL and a Clickhouse database.

## Requirements
- Rust v1.96.0
- Cargo v1.96.0 (included in Rust)
- At least one database (either PostgreSQL or Clickhouse)


## Configuration
Clone/download this repository, head to its directory and run `cargo run` in your terminal of choice\
After running this program for the first time, edit the `configs/pg_conf.json` and `configs/ch_conf.json` files to include your database credentials.


## Usage
After setting-up your login credentials, you may run this project with `cargo run -- [args]`\
Replace [args] with your desired arguments : 
- `--engine [ch/pg/both]` chooses the databases that will be benchmarked (default: Both)
- `--runs [integer]` chooses the number of times each query should be tested (default: 5)

The results of the benchmark are saved within the `output` directory of this project

## Interpreting results
- **Ratio > 1.0** > PostgreSQL faster
- **Ratio < 1.0** > ClickHouse faster
- **A result is 0** > This query received no answer/is invalid
- **A ratio is inf or 0** > Clickhouse(inf) or PostgreSQL(O) did not answer this query  


## Example
```
cargo run -- --engine both --runs 3
+--------------------+-----------------+-----------------+------------------+--------------+
| engine             | count_per_level | errors_per_hour | p95_per_endpoint | point_lookup |
+--------------------+-----------------+-----------------+------------------+--------------+
| PostgreSQL         | 331.757         | 354.922         | 3696.198         | 0.36         |
+--------------------+-----------------+-----------------+------------------+--------------+
| Clickhouse         | 14.135          | 21.463          | 55.652           | 2.913        |
+--------------------+-----------------+-----------------+------------------+--------------+
| Ratio (PGSQL / CH) | 23.471          | 16.536          | 66.416           | 0.124        |
+--------------------+-----------------+-----------------+------------------+--------------+
Results written to output/2026-06-18_14-44-59.csv
```
### Todo
- [ ] Also log the lowest and highest time a query took
- [ ] Support for custom queries instead of using a pre-set
- [ ] Uploading the specs of the servers the benchmark ran on as well as the results
- [ ] Displaying "err" instead of "0" and/or "inf" upon query failure

