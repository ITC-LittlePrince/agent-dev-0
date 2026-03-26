use crate::*;
use futures::StreamExt;
use regex::Regex;
use std::collections::BTreeMap;

use crate::utils::log_out;

pub(crate) async fn test_tools_hello(model: &str) -> Result<(), String> {
    let client = wreq::Client::new();
    let base_url_0 = format!(
        "{}:{}/v1",
        LM_STUDIO
            .read()
            .await
            .get("HOST")
            .unwrap()
            .as_str()
            .unwrap(),
        LM_STUDIO
            .read()
            .await
            .get("PORT")
            .unwrap()
            .as_str()
            .unwrap(),
    );
    let url_0 = format!("{}/{}", base_url_0, String::from("responses"));
    // let req0 = client
    //     .post(model_url_0)
    //     .json(
    //         serde_json::json!({
    //         "model": "lfm2.5-1.2b-thinking",
    //         "input": "Hello",
    //         "stream": true
    //         })
    //         .as_str()
    //         .unwrap(),
    //     )
    //     .send()
    //     .await
    //     .unwrap();
    // println!("{:?}", url_0);

    let temp_req0 = match client
        .post(url_0)
        .json(&serde_json::json!({
            "model": model,
            // "input": "Вызови функцию say_hello 'Для Терри Фишера'".to_string(),
            // "input": "Вызови функцию sum_nums 'Сложение двух чисел 13.0007 и 0.000079'".to_string(),
            // "input": "sub_nums чисел 2.0007 и 5.000079",
            // "input": "[calc_numbers] Числа 13.0007 и 0.000079 операция деление",
            // "input": "What is the weather like in Boston today?",
            "input": "Ты помнишь что было в прошлом разговоре?",
            "tools": [
                {
                    "type": "function",
                    "name": "say_hello",
                    "description": "Поприветствуй пользователя",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "say_user": {
                                "type": "string",
                                "description": "Имя пользователя для приветствия"
                            }
                        },
                        "required": ["say_user"]
                    }
                },
                {
                    "type": "function",
                    "name": "calc_numbers",
                    "description": "Действия с двумя числоами",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "a": {
                                "type": "number",
                                "description": "Первое число"
                            },
                            "b": {
                                "type": "number",
                                "description": "Второе число"
                            },
                            "operation": {
                                "type": "string",
                                "enum": ["-", "+", "/", "*"]
                            }
                        },
                        "required": ["a", "b", "operation"]
                    }
                }
            ],
            "tool_choice": "auto",
            // "tool_choice": ["say_hello"],
            "max_tokens": 8192,
            "temperature": 0.8,
            "stream": true,
        }))
        .header_append(
            wreq::header::HeaderName::from_static("content-type"),
            wreq::header::HeaderValue::from_static("application/json"),
        )
        .send()
        .await
        .ok()
    {
        Some(x) => x,
        None => {
            return Err("Error code 0x0002".to_string());
        }
    };
    let mut stream = temp_req0.bytes_stream();

    let mut indexed_types_0: BTreeMap<String, u32> = BTreeMap::new();

    while let Some(item) = stream.next().await {
        let bind0 = item.unwrap().to_vec();
        let temp_data_0 = str::from_utf8(bind0.as_slice()).unwrap();
        // let temp_data_1 = temp_data_0.spl
        let temp_data_1: Vec<&str> = temp_data_0.rsplitn(2, "data: ").collect();
        let obj_json_0: serde_json::Value =
            serde_json::from_str(temp_data_1[0]).unwrap_or_default();
        if obj_json_0 != serde_json::Value::Null {
            match obj_json_0.get("type") {
                Some(_type) => {
                    if (PROJECT_PARAMS
                        .lock()
                        .await
                        .get("TRACE_DELTA")
                        .unwrap()
                        .as_bool()
                        .unwrap())
                    {
                        if let Some(data_0) = _type.clone().as_str() {
                            if let None = indexed_types_0.get(&data_0.to_owned()) {
                                let count_0 = (indexed_types_0.len() + 1) as u32;
                                indexed_types_0.insert(data_0.to_owned(), count_0);
                            }
                        }
                        // println!("process: {:?}", _type);
                        // println!("Progress: {:?}", _type.as_str().unwrap());
                        match _type.as_str().unwrap() {
                            // Indexed actions: (5, "response.reasoning_text.delta")
                            "response.reasoning_text.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (96, 96, 192)).await;
                                }
                            }
                            "response.reasoning_summary_text.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (192, 192, 192)).await;
                                }
                            }
                            "response.refusal.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (192, 192, 192)).await;
                                }
                            }
                            // Indexed actions: (8, "response.output_text.delta")
                            "response.output_text.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (192, 255, 128)).await;
                                }
                            }
                            "response.custom_tool_call_input.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (192, 192, 192)).await;
                                }
                            }
                            "response.function_call_arguments.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (192, 192, 192)).await;
                                }
                            }
                            "response.mcp_call_arguments.delta" => {
                                if let Some(delta0) = obj_json_0.get("delta") {
                                    log_out(delta0.as_str().unwrap(), (192, 192, 192)).await;
                                }
                            }
                            _ => {}
                        }
                    }
                    if (PROJECT_PARAMS
                        .lock()
                        .await
                        .get("TRACE_DONE")
                        .unwrap()
                        .as_bool()
                        .unwrap())
                    {
                        match _type.as_str().unwrap() {
                            // Indexed actions: (6, "response.reasoning_text.done")
                            "response.reasoning_text.done" => {
                                if let Some(text0) = obj_json_0.get("text") {
                                    log_out("\n", (0, 0, 0)).await;
                                    let text1 = text0.as_str().unwrap().trim_ascii_start();
                                    log_out_back_ln(text1.to_string(), (32, 64, 128), (32, 0, 32))
                                        .await;
                                }
                            }
                            "response.reasoning_summary_text.done" => {
                                if let Some(text0) = obj_json_0.get("text") {
                                    log_out_back_ln(text0.to_string(), (192, 192, 192), (0, 0, 0))
                                        .await;
                                }
                            }
                            "response.refusal.done" => {
                                if let Some(refusal0) = obj_json_0.get("refusal") {
                                    log_out_back_ln(
                                        refusal0.to_string(),
                                        (192, 192, 192),
                                        (0, 0, 0),
                                    )
                                    .await;
                                }
                            }
                            // Indexed actions: (9, "response.output_text.done")
                            "response.output_text.done" => {
                                if let Some(text0) = obj_json_0.get("text") {
                                    log_out("\n", (0, 0, 0)).await;
                                    let text1 = text0.as_str().unwrap().trim_ascii_start();
                                    log_out_back_ln(
                                        text1.to_string(),
                                        (255, 192, 255),
                                        (32, 64, 96),
                                    )
                                    .await;
                                }
                            }
                            "response.custom_tool_call_input.done" => {
                                if let Some(input0) = obj_json_0.get("input") {
                                    log_out_back_ln(input0.to_string(), (192, 192, 192), (0, 0, 0))
                                        .await;
                                }
                            }
                            // Indexed actions: (11, "response.function_call_arguments.done")
                            "response.function_call_arguments.done" => {
                                if let Some(arguments0) = obj_json_0.get("arguments") {
                                    log_out_back_ln(
                                        arguments0.to_string(),
                                        (255, 32, 32),
                                        (0, 96, 64),
                                    )
                                    .await;
                                }
                            }
                            "response.mcp_call_arguments.done" => {
                                if let Some(arguments0) = obj_json_0.get("arguments") {
                                    log_out_back_ln(
                                        arguments0.to_string(),
                                        (192, 192, 192),
                                        (0, 0, 0),
                                    )
                                    .await;
                                }
                            }
                            _ => {}
                        }
                    }
                    match _type.as_str().unwrap() {
                        // Indexed actions: (1, "response.created")
                        "response.created" => {
                            if let Some(resp0) = obj_json_0.get("response") {
                                if let Some(tools0) = resp0.get("tools") {
                                    log_out_ln(tools0.to_string(), (255, 64, 32)).await;
                                }
                                if let Some(tool_choice0) = resp0.get("tool_choice") {
                                    log_out_ln(tool_choice0.to_string(), (192, 32, 64)).await;
                                }
                            }
                        }
                        "response.failed" => {
                            if let Some(resp0) = obj_json_0.get("response") {
                                if let Some(tools0) = resp0.get("tools") {
                                    log_out_ln(tools0.to_string(), (255, 0, 0)).await;
                                }
                            }
                        }
                        // Indexed actions: (11, "response.completed")
                        "response.completed" => {
                            log_out("\n", (0, 0, 0)).await;
                            // tokio::time::sleep(tokio::time::Duration::from_secs(2));
                            if let Some(resp0) = obj_json_0.get("response") {
                                if let Some(output) = resp0.get("output") {
                                    if let Some(output_list) = output.as_array() {
                                        log_out("\n", (0, 0, 0)).await;
                                        for message0 in output_list {
                                            log_out_back_ln(
                                                format!("\t{}", message0.to_string()),
                                                (0, 255, 64),
                                                (32, 32, 32),
                                            )
                                            .await;
                                        }
                                    }
                                }
                            }
                        }
                        "response.incomplete" => {
                            log_out_back_ln(
                                "[status] incomplete".to_string(),
                                (192, 192, 0),
                                (0, 0, 0),
                            )
                            .await;
                        }
                        "response.mcp_call.failed" => {
                            log_out_back_ln(
                                "[status] mcp_call failed".to_string(),
                                (255, 0, 0),
                                (0, 0, 0),
                            )
                            .await;
                        }
                        "response.mcp_call.completed" => {
                            log_out_back_ln(
                                "[status] mcp_call completed".to_string(),
                                (0, 255, 0),
                                (0, 0, 0),
                            )
                            .await;
                        }
                        _ => {}
                    }
                }
                None => {}
            }
            // println!("{:?}", obj_json_0.get("text"));
            // println!("obj_json_0 : {:?}", obj_json_0.get("type"));
        }
    }

    if (PROJECT_PARAMS
        .lock()
        .await
        .get("TRACE_INSTRUCTS")
        .unwrap()
        .as_bool()
        .unwrap())
    {
        let mut indexed_types_1: BTreeMap<u32, String> = BTreeMap::new();
        for elem0 in indexed_types_0.iter() {
            indexed_types_1.insert(elem0.1.clone(), elem0.0.clone());
        }
        for elem0 in indexed_types_1.iter() {
            println!("\tIndexed actions: {:?}", elem0);
        }
        // Indexed actions: (1, "response.created")
        // Indexed actions: (2, "response.in_progress")
        // Indexed actions: (3, "response.output_item.added")
        // Indexed actions: (4, "response.content_part.added")
        // Indexed actions: (5, "response.reasoning_text.delta")
        // Indexed actions: (6, "response.reasoning_text.done")
        // Indexed actions: (7, "response.output_item.done")
        // Indexed actions: (8, "response.output_text.delta")
        // Indexed actions: (9, "response.output_text.done")
        // Indexed actions: (10, "response.content_part.done")
        // Indexed actions: (11, "response.completed")
    }

    println!();

    // let req1: serde_json::Value = req0.json::<serde_json::Value>().await.unwrap();
    // println!("{:?}", req1);

    Ok(())
}

pub(crate) async fn test_chat_tools_cycle(model: &str) -> Result<(), String> {
    // let mut messages_history: BTreeMap<usize, serde_json::Value> = BTreeMap::new();
    // let mut messages_active: BTreeMap<usize, serde_json::Value> = BTreeMap::new();

    let mut messages_global = crate::utils::Messages::init(4).await;

    // Блокирующая операция чтения
    let stdin = tokio::io::stdin();
    use tokio::io::AsyncBufReadExt;
    let mut reader = tokio::io::BufReader::new(stdin).lines();

    loop {
        // Асинхронно читаем строку
        crate::utils::log_out("> ", (128, 200, 32)).await;
        let line = match reader.next_line().await {
            Ok(Some(line)) => line,
            Ok(None) => {
                crate::utils::log_out_ln("\rSuccess input".to_string(), (0, 255, 128)).await;
                break;
            }
            Err(e) => {
                crate::utils::log_out_ln("\rProblem input".to_string(), (192, 0, 128)).await;
                eprintln!("Ошибка при чтении: {}", e);
                continue;
            }
        };
        if line.trim().eq("exit") {
            crate::utils::log_out_back_ln(
                "Завершение программы".to_string(),
                (64, 192, 32),
                (0, 32, 16),
            )
            .await;
            break;
        }

        let msg0 = crate::utils::message::Message {
            name: "terminal0".to_string(),
            role: crate::utils::message::Role::User,
            content: line,
            tool_calls: Vec::new(),
        };
        // crate::utils::log_out_ln(format!("{:?}", msg0), (255, 128,128)).await;
        // messages_global.active.write().await.push(msg0);
        messages_global.add(msg0).await;
        let resp_ai_0 = chat_completitions(model, messages_global.active.clone()).await;
        // println!("Chat :\n{:?}", messages_global);
    }

    // println!("Chat :\n{:?}", messages_global);

    // println!();

    // let req1: serde_json::Value = req0.json::<serde_json::Value>().await.unwrap();
    // println!("{:?}", req1);

    Ok(())
}

pub(crate) async fn chat_completitions(
    model: &str,
    messages: Vec<crate::utils::message::Message>,
) -> Result<serde_json::Value, String> {
    crate::utils::log_out_ln(serde_json::to_string(&messages).unwrap(), (128, 255, 32)).await;

    let client = wreq::Client::new();
    let base_url_0 = format!(
        "{}:{}",
        LM_STUDIO
            .read()
            .await
            .get("HOST")
            .unwrap()
            .as_str()
            .unwrap(),
        LM_STUDIO
            .read()
            .await
            .get("PORT")
            .unwrap()
            .as_str()
            .unwrap(),
    );
    let url_0 = format!("{}/{}", base_url_0, String::from("v1/chat/completions"));

    let temp_req0 = match client
        .post(url_0)
        .json(&serde_json::json!({
            "model": model.to_string(),
            "messages": messages,
            "tools": [
              {
                "type": "function",
                "function": {
                  "name": "get_current_weather",
                  "description": "Получите информацию о текущей погоде в заданном месте",
                  "parameters": {
                    "type": "object",
                    "properties": {
                      "location": {
                        "type": "string",
                        "description": "Город и штат, например, Сан-Франциско, Калифорния."
                      },
                      "unit": {
                        "type": "string",
                        "enum": ["celsius", "fahrenheit"]
                      }
                    },
                    "required": ["location"]
                  }
                }
              }
            ],
            "tool_choice": "auto",
            "context_length": 2048,
            "temperature": 0.95,
            "frequency_penalty": 1.05,
            "stream": true,
        }))
        .header_append(
            wreq::header::HeaderName::from_static("content-type"),
            wreq::header::HeaderValue::from_static("application/json"),
        )
        .send()
        .await
        .ok()
    {
        Some(x) => x,
        None => {
            return Err("Error code 0x0002".to_string());
        }
    };
    let mut stream = temp_req0.bytes_stream();

    let mut res_role = "".to_string();
    let mut res_content = "".to_string();
    // let mut res_tool_calls: BTreeMap<usize, (String, String)> = BTreeMap::new();
    // let mut res_tool_calls: serde_json::Value = serde_json::json!({});
    let mut all_tool_calls0: Vec<crate::utils::message::ToolCalls> = Vec::new();

    while let Some(item) = stream.next().await {
        let bind0 = item.unwrap().to_vec();
        let temp_data_0 = str::from_utf8(bind0.as_slice()).unwrap();
        // let temp_data_1 = temp_data_0.spl
        // println!("{:?}", temp_data_0);
        let temp_data_1: Vec<&str> = temp_data_0.rsplitn(2, "data: ").collect();
        let obj_json_0: serde_json::Value =
            serde_json::from_str(temp_data_1[0]).unwrap_or_default();
        if obj_json_0 != serde_json::Value::Null {
            if let Some(choice0) = obj_json_0.get("choices") {
                if let Some(messages0) = choice0.as_array() {
                    for message0 in messages0 {
                        if let Some(delta0) = message0.get("delta") {
                            if let Some(role0) = delta0.get("role") {
                                res_role = role0.as_str().unwrap().into();
                            }
                            if let Some(content0) = delta0.get("content") {
                                if let Some(chars0) = content0.as_str() {
                                    crate::utils::log_out(chars0, (32, 192, 32)).await;
                                    res_content += chars0;
                                }
                            }
                            if let Some(tool_calls) = delta0.get("tool_calls") {
                                // println!("tool_calls {:?}", tool_calls.clone());
                                // ToolCalls
                                // let tool_calls0: Vec<BTreeMap<String, serde_json::Value>> = serde_json::from_value(tool_calls.clone()).unwrap();
                                let tool_calls0: Vec<crate::utils::message::ToolCalls> =
                                    serde_json::from_value(tool_calls.clone()).unwrap();
                                let obj0 = tool_calls0.last().unwrap();
                                // println!("tool_calls {:?}", obj0);
                                all_tool_calls0.push(obj0.clone());
                                // res_tool_calls[]
                            }
                            // if let Some(tool_calls) = delta0.get("tool_calls") {
                            //     if let Some(tool_calls0) = tool_calls.as_array() {
                            //         for tool_call0 in tool_calls0 {
                            //             if let Some(index0) = tool_call0.get("index") {
                            //                 let id0 = index0.as_u64().unwrap() as usize;
                            //                 res_tool_calls
                            //                     .as_object_mut()
                            //                     .unwrap()
                            //                     .entry(id0.to_string())
                            //                     .or_insert(serde_json::json!({}));
                            //                 if let Some(function0) = tool_call0.get("function") {
                            //                     if let Some(name0) = function0.get("name") {
                            //                         res_tool_calls
                            //                             .as_object_mut()
                            //                             .unwrap()
                            //                             .get_mut(&id0.to_string())
                            //                             .unwrap()
                            //                             .as_object_mut()
                            //                             .unwrap()
                            //                             .insert("name".into(), name0.clone());
                            //                     }
                            //                     if let Some(arguments0) = function0.get("arguments")
                            //                     {
                            //                         if arguments0.clone() != "".to_string() {
                            //                         	let arguments1: serde_json::Value = serde_json::from_str(arguments0.as_str().unwrap()).unwrap();
                            //                          	// println!("arguments1: {:?}", arguments0.as_str().unwrap());
                            //                          	res_tool_calls
                            //                                 .as_object_mut()
                            //                                 .unwrap()
                            //                                 .get_mut(&id0.to_string())
                            //                                 .unwrap()
                            //                                 .as_object_mut()
                            //                                 .unwrap()
                            //                                 .insert("arguments".into(), arguments1.clone());
                            //                         }
                            //                     }
                            //                     // println!(
                            //                     //     "{} | {:?} - {:?}",
                            //                     //     id0, function0, res_list_tool_calls
                            //                     // );
                            //                 }
                            //             }
                            //             // println!("{:?}", tool_calls);
                            //             // crate::utils::log_out(&tool_call0.to_string(), (255,32,0)).await;
                            //         }
                            //     }
                            // }
                        }
                    }
                }
                // if let Some(output0) = choice0.get("content") {
                //    	crate::utils::log_out(output0.as_str(), (255, 255, 0)).await;
                // }
            }
            // if let Some(object0) = obj_json_0.get("object") {
            //     if let Some(chars0) = object0.as_str() {
            //     	println!("chars0: {:?}", chars0);
            //     }
            // }
            // println!("{:?}", obj_json_0);
        }
    }
    println!();

    let mut res_tool_calls: Vec<serde_json::Value> = Vec::new();
    let mut max_index0 = 0;
    max_index0 = all_tool_calls0.iter().map(|x| x.index).max().unwrap();
    for _ in 0..=max_index0 {
        res_tool_calls.push(serde_json::json!({}));
    }
    // for obj0 in res_tool_calls.iter_mut() {
    // }
    for tools0 in &all_tool_calls0 {
        if let Some(_obj0) = res_tool_calls.get_mut(tools0.index) {
            if let Some(obj0) = _obj0.as_object_mut() {
                obj0.insert(
                    "type".to_owned(),
                    serde_json::Value::String(tools0.r#type.clone()),
                );
                obj0.insert("function".to_owned(), serde_json::json!({}));
            }
        }
    }
    for tools0 in all_tool_calls0 {
        if let Some(_obj0) = res_tool_calls.get_mut(tools0.index) {
            if let Some(obj0) = _obj0.as_object_mut() {
                match tools0.function {
                    crate::utils::message::ToolCallsFunction::Full { arguments, name } => {
                        if let Some(edit0) = obj0.get_mut("function") {
                            if let Some(edit_json0) = edit0.as_object_mut() {
                                edit_json0
                                    .insert("name".to_owned(), serde_json::Value::String(name));
                            }
                        }
                        // println!("\t{:?}\t{:?}", tools0.index, name);
                    }
                    crate::utils::message::ToolCallsFunction::Half { arguments } => {
                        if let Some(edit0) = obj0.get_mut("function") {
                            if let Some(edit_json0) = edit0.as_object_mut() {
                                let args0: serde_json::Value = serde_json::from_str(arguments.as_str()).unwrap();
                                edit_json0.insert(
                                    "arguments".to_owned(),
                                    args0,
                                );
                            }
                        }
                        // println!("\t{:?}\t{:?}", tools0.index, arguments);
                    }
                    _ => {}
                }
            }
        }
    }

    // println!("\n\t{:?}\n", res_tool_calls);
    // println!("{:?}\n{:?}\n{:?}", res_role, res_content, res_tool_calls);
    // crate::utils::log_out_ln("".into(), (0,0,0)).await;

    // to messages
    Ok(serde_json::json!({
        "role": res_role,
        "content": res_content,
        "ttol_calls": res_tool_calls,
    }))
}
