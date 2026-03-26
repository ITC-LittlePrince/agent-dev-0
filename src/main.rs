use anyhow::Result;
use bytes::Bytes;
use futures::task::LocalSpawnExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, to_string};
use std::collections::*;
use std::collections::{BTreeMap, HashMap};
use std::fmt::format;
use std::io::{Write, stdout};
use std::sync::{Arc, LazyLock};
use std::{env, vec};
use tokio::io::AsyncWriteExt;
use tokio::sync::{Mutex, RwLock};

use futures::{StreamExt, TryFutureExt};

use rand::seq::IndexedRandom;
use rand::{Rng, rng};

use crate::utils::{log_out, log_out_back_ln, log_out_ln};

static PROJECT_PARAMS: LazyLock<Arc<Mutex<BTreeMap<String, serde_json::Value>>>> =
    LazyLock::new(|| {
        Arc::new(Mutex::new(BTreeMap::from([
            ("TRACE_DELTA".to_string(), serde_json::json!(true)),
            ("TRACE_DONE".to_string(), serde_json::json!(false)),
            ("TRACE_INSTRUCTS".to_string(), serde_json::json!(false)),
        ])))
    });
static PROJECT_TREE: LazyLock<Arc<BTreeMap<String, serde_json::Value>>> = LazyLock::new(|| {
    Arc::new(BTreeMap::from([
        (
            ".architect.0".to_string(),
            serde_json::json!({
                "max_context": ( 1024 * 1024 * 1 ),
            }),
        ),
        (
            ".doctrine.0".to_string(),
            serde_json::json!({
                "max_context": ( 1024 * 1024 * 1 ),
            }),
        ),
    ]))
});
static PROJECT_CALL_TOOLS: LazyLock<Arc<Mutex<BTreeMap<String, serde_json::Value>>>> =
    LazyLock::new(|| Arc::new(Mutex::new(BTreeMap::new())));

static LM_STUDIO: LazyLock<Arc<RwLock<BTreeMap<String, serde_json::Value>>>> =
    LazyLock::new(|| {
        Arc::new(RwLock::new(BTreeMap::from([
            ("HOST".to_string(), serde_json::json!("http://127.0.0.1")),
            ("PORT".to_string(), serde_json::json!("60006")),
        ])))
    });

static STDERR: LazyLock<Arc<Mutex<tokio::io::Stderr>>> =
    LazyLock::new(|| Arc::new(Mutex::new(tokio::io::stderr())));

static STDOUT: LazyLock<Arc<Mutex<tokio::io::Stdout>>> =
    LazyLock::new(|| Arc::new(Mutex::new(tokio::io::stdout())));

mod example;
mod utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // .with_endpoint("http://127.0.0.1:60006/v1")
    // "lfm2.5-1.2b-thinking".to_string();

    #[derive(Debug, Clone)]
    enum TaskState {
        Err(String),
        Ok(()),
    }

    let rt0 = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(2)
        .build()
        .unwrap();

    let mut task_status0 = Arc::new(Mutex::new(Vec::new()));

    let task_status1 = Arc::clone(&task_status0);
    rt0.block_on(async move {
        // let model_name = "lfm2.5-1.2b-thinking";
        let model_name = "lfm2.5-1.2b-instruct";

        // println!(
        //     "PROJECT_PARAMS : {:?}",
        //     PROJECT_PARAMS
        //         .lock()
        //         .await
        //         .get("TRACE_DELTA")
        //         .unwrap()
        //         .as_bool()
        //         .unwrap()
        // );

        match utils::check_model(model_name.clone()).await.ok() {
            Some(x) => {
                task_status1.lock().await.push(TaskState::Ok(()));
            }
            None => {
                task_status1
                    .lock()
                    .await
                    .push(TaskState::Err(format!("check model {:?}", model_name)));
            }
        }
        match example::test_chat_tools_cycle(model_name.clone()).await.ok() {
            Some(x) => {
                task_status1.lock().await.push(TaskState::Ok(()));
            }
            None => {
                task_status1.lock().await.push(TaskState::Err(format!(
                    "test chat tools cycle model {:?}",
                    model_name
                )));
            }
        }
        // match example::test_tools_hello(model_name.clone()).await.ok() {
        //     Some(x) => {
        //         task_status1.lock().await.push(TaskState::Ok(()));
        //     }
        //     None => {
        //         task_status1.lock().await.push(TaskState::Err(format!(
        //             "test tools hello model {:?}",
        //             model_name
        //         )));
        //     }
        // }
        // match example::test_tools_completitions(model_name.clone()).await.ok() {
        //     Some(x) => {
        //         task_status1.lock().await.push(TaskState::Ok(()));
        //     }
        //     None => {
        //         task_status1.lock().await.push(TaskState::Err(format!(
        //             "test tools completitions model {:?}",
        //             model_name
        //         )));
        //     }
        // }

        // tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
    });
    println!("EXIT. Status tasks:");
    let task_status2 = Arc::clone(&task_status0);
    rt0.block_on(async move {
        for task_stste in task_status2.lock().await.iter() {
            match task_stste {
                TaskState::Ok(x0) => {
                    println!("\t-> {:?}", x0);
                }
                TaskState::Err(err0) => {
                    eprintln!("\t-> {:?}", err0);
                }
            }
        }
        println!("PROJECT_CALL_TOOLS: {:?}", PROJECT_CALL_TOOLS.lock().await);
    });

    Ok(())
}
