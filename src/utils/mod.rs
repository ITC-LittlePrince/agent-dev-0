use crate::*;

pub(crate) async fn log_out(msg: &str, color: (u8, u8, u8)) {
    let color0 = format!("\x1b[38;2;{};{};{}m", color.0, color.1, color.2);
    let clear0 = "\x1b[0m";
    let res0 = format! {"{}{}{}", color0, msg, clear0};
    STDOUT
        .lock()
        .await
        .write_all(res0.as_bytes())
        .await
        .unwrap();
    STDOUT.lock().await.flush().await.unwrap();
}

pub(crate) async fn log_out_ln(msg: String, color: (u8, u8, u8)) {
    let color0 = format!("\x1b[38;2;{};{};{}m", color.0, color.1, color.2);
    let clear0 = "\x1b[0m";
    let filler0 = "\x1b[2K";
    let res0 = format! {"{}{}{}{}\n", color0, filler0, msg, clear0};
    STDOUT
        .lock()
        .await
        .write_all(res0.as_bytes())
        .await
        .unwrap();
    STDOUT.lock().await.flush().await.unwrap();
}

pub(crate) async fn log_out_back_ln(msg: String, color_fg: (u8, u8, u8), color_bg: (u8, u8, u8)) {
    let color_fg0 = format!("\x1b[38;2;{};{};{}m", color_fg.0, color_fg.1, color_fg.2);
    let color_bg0 = format!("\x1b[48;2;{};{};{}m", color_bg.0, color_bg.1, color_bg.2);
    let clear0 = "\x1b[0m";
    let filler0 = "\x1b[2K";
    let res0 = format! {"{}{}{}{}{}\n", color_fg0, color_bg0, filler0, msg, clear0};
    STDOUT
        .lock()
        .await
        .write_all(res0.as_bytes())
        .await
        .unwrap();
    STDOUT.lock().await.flush().await.unwrap();
}

pub(crate) fn colored_out(msg: String, color_fg: (u8, u8, u8), color_bg: (u8, u8, u8)) -> String {
    let color_fg0 = format!("\x1b[38;2;{};{};{}m", color_fg.0, color_fg.1, color_fg.2);
    let color_bg0 = format!("\x1b[48;2;{};{};{}m", color_bg.0, color_bg.1, color_bg.2);
    let clear0 = "\x1b[0m"; // Сброс всех стилей
    format!("{}{}{}{}", color_fg0, color_bg0, msg, clear0)
}

pub(crate) async fn check_model(model: &str) -> Result<(), String> {
    let client = wreq::Client::new();

    let base_url_0 = format!(
        "{}:{}/api/v1",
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
    let model_url_0 = format!("{}/{}", base_url_0, String::from("/models"));
    let req0 = match client.get(model_url_0).send().await.ok() {
        Some(x) => x,
        None => {
            return Err("Error code 0x0001".to_string());
        }
    };

    let req1: serde_json::Value = req0.json::<serde_json::Value>().await.unwrap();

    for datase0 in req1
        .as_object()
        .unwrap()
        .get("models")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
    {
        if datase0
            .as_object()
            .unwrap()
            .get("key")
            .unwrap()
            .as_str()
            .unwrap()
            == model
        {
            // println!(
            //     "{:?}",
            //     datase0
            //         .as_object()
            //         .unwrap()
            //         .get("key")
            //         .unwrap()
            //         .as_str()
            //         .unwrap()
            // );
            return Ok(());
        }
    }
    Err(format!("Model not found : {:?}", model))
}

pub(crate) async fn parse_pythonic_toool(row_pythonic_code: String) -> (String, serde_json::Value) {
    // <|tool_call_start|>[say_hello(user_name='Terry Fischer')]<|tool_call_end|>
    // println!("Tool functions: {:?}", row_pythonic_code);
    let re0 = regex::Regex::new(r"(?m)(\|>)(?<row>\[.*\])(<\|)").unwrap();
    let re1 = regex::Regex::new(r"(?m)(\[)(?<func>[[:word:]]*)(\()").unwrap();
    let re2 = regex::Regex::new(r"(?m)^(\[[[:word:]]+\()(?<raw_args>.*)(\)\])$").unwrap();
    let re3 = regex::Regex::new(r"(?m)(?<arg_left>[[:word:]]*)=").unwrap();
    // let raw_data_0 = r#"
    // <|tool_call_start|>[say_hello(name="Hello Terry Fisher")]<|tool_call_end|>
    // <|tool_call_start|>[sum_nums(a=13.0007, b=0.000079)]<|tool_call_end|>
    // <|tool_call_start|>[sub_nums(a=5.76, b=7.009)]<|tool_call_end|>
    // Сожаллю! Давай приветствую Тере Фишура. Вот ваше запрос в JSON-формате:
    // ```json
    // {
    //   "name": "say_hello",
    //   "arguments": {
    //     "user_name": "Terry Fish"
    //   }
    // }
    // ```
    // "#;

    let raw_data_0 = row_pythonic_code.as_str();

    let tools0: Vec<(String, serde_json::Value)> = re0
        .captures_iter(raw_data_0)
        .map(|caps| {
            let row0 = caps.name("row").unwrap().as_str();
            let caps1 = re1.captures(row0).unwrap();
            let caps2 = re2.captures(row0).unwrap();
            let caps3: Vec<&str> = re3
                .captures_iter(&caps2["raw_args"])
                .map(|cap4| match cap4.name("arg_left") {
                    Some(_x) => _x.as_str(),
                    None => "",
                })
                .filter(|m| !m.is_empty())
                .collect();
            let caps4 = re3.replace_all(&caps2["raw_args"], r#""$arg_left":"#);
            let re_literal_0 = regex::Regex::new(r"(?x)'").unwrap();
            let caps5 = re_literal_0.replace_all(&caps4, r#"""#);
            let caps6 = format!("{}{}{}", "{", caps5, "}");
            // println!("\ncaps3: {:?}\n", caps6);
            let caps7: serde_json::Value = serde_json::from_str(caps6.as_str()).unwrap();

            (caps1.name("func").unwrap().as_str().to_string(), caps7)
        })
        // .filter(|m| !m.is_empty())
        .collect();

    // println!("\n{:?}\n", tools0);

    match tools0.last() {
        Some(x) => {
            return x.clone();
        }
        None => {
            return (
                "error-example".to_string(),
                serde_json::Value::String("Error parse [tool-call]".to_string()),
            );
        }
    }
}

pub(crate) mod message {
    use std::collections::BTreeMap;

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    #[serde(untagged)]
    pub(crate) enum ToolCallsFunction {
    	Full { arguments: String, name: String, },
    	Half { arguments: String, },
    }
    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    pub(crate) struct ToolCalls {
	    pub(crate) index: usize,
	    pub(crate) r#type: String,
        pub(crate) r#function: ToolCallsFunction,
        // #[serde(skip_serializing_if = "String::is_empty")]
		// pub(crate) id: String,
    	pub(crate) id: Option<String>,
    }

    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    // #[serde(rename_all = "lowercase")]
    pub(crate) enum Role {
        #[serde(rename = "system")]
        System,
        #[serde(rename = "user")]
        User,
        #[serde(rename = "assistant")]
        Assistant,
        #[serde(rename = "tool")]
        Tool,
        #[serde(rename = "function")]
        Function,
        #[serde(rename = "developer")]
        Developer,
    }
    impl std::fmt::Display for Role {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Role::System => write!(f, "system"),
                Role::User => write!(f, "user"),
                Role::Assistant => write!(f, "assistant"),
                Role::Tool => write!(f, "tool"),
                Role::Function => write!(f, "function"),
                Role::Developer => write!(f, "developer"),
            }
        }
    }
    #[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
    pub(crate) struct Message {
        pub(crate) name: String,
        pub(crate) role: Role,
        pub(crate) content: String,
        pub(crate) tool_calls: Vec<ToolCalls>,
    }
    impl Message {
        pub(crate) fn new(role: Role, name: impl Into<String>, content: impl Into<String>) -> Self {
            Self {
                role,
                name: name.into(),
                content: content.into(),
                tool_calls: Vec::new(),
            }
        }
    }
}

// #[derive(Debug)]
pub(crate) struct Messages {
    pub(crate) space_counter: usize,
    pub(crate) history: BTreeMap<usize, message::Message>,
    pub(crate) active: Vec<message::Message>,
}

impl std::fmt::Debug for Messages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "History ({} items):", self.history.len())?;
        for (idx, msg) in self.history.iter().enumerate() {
            writeln!(
                f,
                "  {} | [{}] {}: {}",
                idx,
                crate::utils::colored_out(
                    msg.1.role.to_string().clone(),
                    match msg.1.role.to_string().clone().as_str() {
                        "system" => (0, 192, 96),
                        "user" => (192, 128, 128),
                        _ => (255, 255, 255),
                    },
                    match msg.1.role.to_string().clone().as_str() {
                        "system" => (0, 0, 0),
                        "user" => (32, 32, 32),
                        _ => (0, 0, 0),
                    }
                ),
                crate::utils::colored_out(
                    msg.1.name.clone(),
                    match msg.1.name.clone().as_str() {
                        "room0" => (128, 128, 255),
                        "terminal0" => (32, 255, 255),
                        _ => (255, 255, 255),
                    },
                    match msg.1.name.clone().as_str() {
                        "room0" => (0, 0, 0),
                        "terminal0" => (32, 16, 16),
                        _ => (0, 0, 0),
                    }
                ),
                msg.1.content
            )?;
        }

        writeln!(f, "Active ({} items):", self.active.len())?;
        for msg in self.active.iter() {
            writeln!(
                f,
                "  [{}] {}: {}",
                crate::utils::colored_out(
                    msg.role.to_string().clone(),
                    match msg.role.to_string().clone().as_str() {
                        "system" => (0, 192, 96),
                        "user" => (192, 128, 128),
                        _ => (255, 255, 255),
                    },
                    match msg.role.to_string().clone().as_str() {
                        "system" => (0, 0, 0),
                        "user" => (32, 32, 32),
                        _ => (0, 0, 0),
                    }
                ),
                crate::utils::colored_out(
                    msg.name.clone(),
                    match msg.name.clone().as_str() {
                        "room0" => (128, 128, 255),
                        "terminal0" => (32, 255, 255),
                        _ => (255, 255, 255),
                    },
                    match msg.name.clone().as_str() {
                        "room0" => (0, 0, 0),
                        "terminal0" => (32, 32, 32),
                        _ => (0, 0, 0),
                    }
                ),
                msg.content
            )?;
        }
        Ok(())
    }
}

impl Messages {
    pub(crate) fn init(space_counter: usize) -> impl std::future::Future<Output = Self> {
        async move {
            Messages {
                space_counter: space_counter,
                history: BTreeMap::new(),
                active: Vec::from([message::Message {
                    role: message::Role::System,
                    name: "room0".to_string(),
                    content: "По возможности отвечать на русском языке".to_string(),
                    tool_calls: Vec::new(),
                }]),
            }
        }
    }
    pub(crate) async fn get_last_hist_id(&self) -> usize {
        let mut id_last = self.history.len();
        for id0 in (0..=(self.history.len())).rev() {
            id_last = match self.history.get(&id0) {
                None => id0,
                Some(_) => id_last,
            };
        }
        id_last
    }
    pub(crate) async fn add(&mut self, message: message::Message) {
        if self.active.len() < (self.space_counter + 1) {
            self.active.push(message.clone());
        } else {
            self.history
                .insert(self.get_last_hist_id().await, self.active[1].clone());
            self.active.remove(1);
            self.active.push(message.clone());
        }
    }
}
