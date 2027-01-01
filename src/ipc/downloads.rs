//! Control-socket commands: async downloads for `vivi-mcp`.

use super::*;
use crate::error::Error;
use crate::player::Player;
use crate::AppWindow;

pub(super) fn download_start(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    let url = args["url"].as_str().ok_or("missing \"url\"")?;
    let target = match args.get("target") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(_) => return Err("\"target\" must be a string".into()),
    };
    let options = match args.get("options") {
        None | Some(Value::Null) => None,
        Some(v) if v.is_object() => Some(v),
        Some(_) => return Err("\"options\" must be an object".into()),
    };
    Ok(crate::downloads::agent::start(url, target, options)?)
}

pub(super) fn download_status(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    let id = args["id"].as_str().ok_or("missing \"id\"")?;
    Ok(crate::downloads::agent::status(id)?)
}

pub(super) fn download_cancel(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    let id = args["id"].as_str().ok_or("missing \"id\"")?;
    Ok(crate::downloads::agent::cancel(id)?)
}

pub(super) fn download_list(_a: &AppWindow, _p: &Player, _args: &Value) -> Result<Value, Error> {
    Ok(crate::downloads::agent::list())
}
