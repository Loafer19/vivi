//! Control-socket commands: async downloads for `vivi-mcp` (#143).

use super::*;
use crate::error::Error;
use crate::player::Player;
use crate::AppWindow;

pub(super) fn download_start(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    crate::downloads::mcp_start(args).map_err(Error::from)
}

pub(super) fn download_status(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    crate::downloads::mcp_status(args).map_err(Error::from)
}

pub(super) fn download_cancel(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    crate::downloads::mcp_cancel(args).map_err(Error::from)
}

pub(super) fn download_list(_a: &AppWindow, _p: &Player, args: &Value) -> Result<Value, Error> {
    crate::downloads::mcp_list(args).map_err(Error::from)
}
