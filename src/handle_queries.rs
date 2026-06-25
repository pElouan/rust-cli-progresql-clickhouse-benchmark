use std::time::Duration;

use postgres::Error;

use crate::handle_results::{
    TableRow,
    dbres_to_tablerow,
};
use crate::{
    handle_databases,
    queries_ch,
    queries_pg,
};

pub struct QueryResults {
    pub shortest: Option<Duration>,
    pub median: Duration,
    pub longest: Option<Duration>,
}

pub fn exec_pg(run_num: u32) -> Result<Vec<TableRow>, Error> {
    let postgres_client: Result<postgres::Client, postgres::Error> =
        handle_databases::connect_psg();
    match postgres_client {
        Ok(mut client) => {
            let queriesresult = queries_pg::execute_pg_queries(&mut client, run_num);
            Ok(dbres_to_tablerow(queriesresult))
        }

        Err(err) => Err(err),
    }
}

pub fn exec_ch(run_num: u32) -> Result<Vec<TableRow>, ureq::Error> {
    let clickhouse_connection = handle_databases::connect_clickhouse();
    match clickhouse_connection {
        Ok(client) => {
            let queriesresult = queries_ch::execute_ch_queries(&client.agent, run_num, client.url);
            Ok(dbres_to_tablerow(queriesresult))
        }
        Err(err) => Err(err),
    }
}
