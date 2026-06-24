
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
- `--noratio` disables the Ratio tables
- `--medonly` disables the Shortest & Longest rows

The results of the benchmark are saved within the `output` directory of this project

## Interpreting results
- **Ratio > 1.0** > PostgreSQL faster
- **Ratio < 1.0** > ClickHouse faster
- **A result is 0** > This query received no answer/is invalid
- **A ratio is inf or 0** > Clickhouse(inf) or PostgreSQL(O) did not answer this query  
Please note that if one of the databases is offline, the Ratio rows will not be displayed.

## Example
```
cargo run -- --engine both --runs 5
+--------------------------+-----------------+-----------------+------------------+--------------+
| label                    | count_per_level | errors_per_hour | p95_per_endpoint | point_lookup |
+--------------------------+-----------------+-----------------+------------------+--------------+
| PostgreSQL Short         | 304.549         | 160.446         | 11554.571        | 0.272        |
+--------------------------+-----------------+-----------------+------------------+--------------+
| PostgreSQL Med           | 313.588         | 163.632         | 11832.131        | 0.284        |
+--------------------------+-----------------+-----------------+------------------+--------------+
| PostgreSQL Long          | 355.433         | 167.988         | 12282.901        | 0.303        |
+--------------------------+-----------------+-----------------+------------------+--------------+
| Clickhouse Short         | 8.204           | 8.424           | 27.539           | 2.216        |
+--------------------------+-----------------+-----------------+------------------+--------------+
| Clickhouse Med           | 9.508           | 8.696           | 28.759           | 2.36         |
+--------------------------+-----------------+-----------------+------------------+--------------+
| Clickhouse Long          | 22.167          | 10.606          | 51.008           | 2.593        |
+--------------------------+-----------------+-----------------+------------------+--------------+
| Ratio Short (PGSQL / CH) | 37.122          | 19.046          | 419.571          | 0.123        |
+--------------------------+-----------------+-----------------+------------------+--------------+
| Ratio Med (PGSQL / CH)   | 32.981          | 18.817          | 411.424          | 0.12         |
+--------------------------+-----------------+-----------------+------------------+--------------+
| Ratio Long (PGSQL / CH)  | 16.034          | 15.839          | 240.803          | 0.117        |
+--------------------------+-----------------+-----------------+------------------+--------------+
Results written to output/2026-06-22_10-24-52.csv```


### Todo
- [x] Also log the lowest and highest time a query took
- [x] Allow the user to disable the display of the shortest & longest times with an argument
- [x] Allow the user to disable the ratio tables with an argument
- [ ] Rewrite the create_ratios & the way the rows are handled via a AllRows struct (containing each possible row) to simplify the code
- [ ] Support for custom queries instead of using a pre-set
- [ ] Uploading the specs of the servers the benchmark ran on as well as the results
- [ ] Displaying "err" instead of "0" and/or "inf" upon query failure

