//! 单账号登录信息落盘：`<配置目录>/codex_oauth_auth.json`。
//!
//! 只存 refresh / id token 与账号标识；access token 只在内存。
//! 格式预留 `protection` 字段：当前为 `plain`（文件权限 0600 保护），将来换 DPAPI / Keychain 时改值。

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{codes, OAuthError};

pub const STORE_FILE: &str = "codex_oauth_auth.json";
pub const STORE_VERSION: u32 = 1;
pub const PROTECTION_PLAIN: &str = "plain";

/// 落盘的账号信息
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredAccount {
    pub version: u32,
    pub protection: String,
    /// 本地稳定 UUID，与上游账号 ID 无关；重新登录不变
    pub account_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// `None` = 已退出登录
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authenticated_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_updated_at: Option<i64>,
}

impl std::fmt::Debug for StoredAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredAccount")
            .field("account_id", &self.account_id)
            .field("workspace_id", &self.workspace_id)
            .field("email", &self.email)
            .field("logged_in", &self.refresh_token.is_some())
            .finish()
    }
}

impl StoredAccount {
    /// 退出登录后的占位记录：只保留本地账号 UUID
    pub fn logged_out(previous: Option<&StoredAccount>) -> Self {
        Self {
            version: STORE_VERSION,
            protection: PROTECTION_PLAIN.to_string(),
            account_id: previous
                .map(|a| a.account_id.clone())
                .filter(|id| !id.is_empty())
                .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string()),
            workspace_id: None,
            email: None,
            refresh_token: None,
            id_token: None,
            authenticated_at: None,
            token_updated_at: None,
        }
    }
}

/// 读取已保存的登录；文件不存在返回 None，损坏返回 Err（调用方不删文件）
pub fn load(path: &Path) -> Result<Option<StoredAccount>, OAuthError> {
    if !path.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(path)
        .map_err(|e| OAuthError::new(codes::STORE_FAILED, format!("cannot read the login file: {e}")))?;
    let account: StoredAccount = serde_json::from_str(&raw)
        .map_err(|e| OAuthError::new(codes::STORE_FAILED, format!("the login file is not valid: {e}")))?;
    if account.account_id.trim().is_empty() {
        return Err(OAuthError::new(codes::STORE_FAILED, "the login file has no account id"));
    }
    Ok(Some(account))
}

/// 原子写入（临时文件 + rename，新建文件 0600）
pub fn save(path: &Path, account: &StoredAccount) -> Result<(), OAuthError> {
    if let Some(parent) = path.parent() {
        #[cfg(unix)]
        let created = !parent.exists();
        std::fs::create_dir_all(parent)
            .map_err(|e| OAuthError::new(codes::STORE_FAILED, format!("cannot create the config dir: {e}")))?;
        #[cfg(unix)]
        if created {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700));
        }
    }
    let content = serde_json::to_string_pretty(account)
        .map_err(|e| OAuthError::new(codes::STORE_FAILED, format!("cannot encode the login file: {e}")))?;
    crate::providers::write_file_atomic(path, &content)
        .map_err(|e| OAuthError::new(codes::STORE_FAILED, format!("cannot write the login file: {e}")))
}
