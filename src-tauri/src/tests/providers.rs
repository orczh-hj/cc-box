use serde_json::json;
use serde_json::Value;
use crate::providers::{
    apply_effective_to_settings, deep_merge_json, delete_at_json_pointer, extract_test_params,
    leaf_paths, merge_provider_meta, migrate_config,
    parse_settings_json, resolve_effective, strip_cc_state_fields, strip_core_env, subtract_equal,
    CommonConfig, Provider, ProviderMeta, ProvidersConfig, AppliedSettings,
    CURRENT_SCHEMA_VERSION,
};

fn make_provider(settings: Value, meta: Option<ProviderMeta>) -> Provider {
    Provider {
        id: "p".to_string(),
        name: "P".to_string(),
        settings_config: settings,
        website_url: None,
        category: None,
        created_at: None,
        sort_index: None,
        notes: None,
        meta,
        icon: None,
        icon_color: None,
        in_failover_queue: false,
    }
}

#[derive(serde::Deserialize)]
struct MergeFixture {
    resolve: Vec<ResolveCase>,
    diff: Vec<DiffCase>,
    migration: Vec<MigrationCase>,
}

#[derive(serde::Deserialize)]
struct DiffCase {
    name: String,
    common: Value,
    effective: Value,
    expected: Value,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolveCase {
    name: String,
    common_enabled: bool,
    common: Value,
    overrides: Value,
    meta: Option<ProviderMeta>,
    effective: Value,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct MigrationCase {
    name: String,
    common_enabled: bool,
    common: Value,
    legacy: Value,
    expected: Value,
}

fn merge_fixture() -> MergeFixture {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/provider-merge/cases.json"
    ))
    .expect("provider-merge fixture must be valid JSON")
}


// 深合并：仅对象与对象递归合并（source 覆盖同名叶值、补新 key），
// 非对象（字符串/数字/null/数组）两向都整体替换，不做逐元素合并
#[test]
fn DeepMerge_Table_001() {
    // (target, source, 期望)
    let cases = [
        (json!({"a": 1}), json!({"a": 2}), json!({"a": 2})),
        (json!({"a": 1}), json!({"b": 2}), json!({"a": 1, "b": 2})),
        (json!({"a": {"x": 1}}), json!({"a": {"y": 2}}), json!({"a": {"x": 1, "y": 2}})),
        (json!({"a": 1}), json!("string"), json!("string")),
        (json!(42), json!({"a": 1}), json!({"a": 1})),
        (
            json!({"l1": {"l2": {"a": 1, "b": 2}}}),
            json!({"l1": {"l2": {"b": 3, "c": 4}}}),
            json!({"l1": {"l2": {"a": 1, "b": 3, "c": 4}}}),
        ),
        (json!({"a": 1}), json!({}), json!({"a": 1})),
        (json!({}), json!({"a": 1}), json!({"a": 1})),
        (json!({"a": 1}), json!({"a": null}), json!({"a": null})),
        (json!({"a": [1]}), json!({"a": [2]}), json!({"a": [2]})),
    ];
    for (target, source, want) in cases {
        assert_eq!(
            deep_merge_json(&target, &source),
            want,
            "target {} source {}",
            target,
            source
        );
    }
}

// ---------- extract_test_params ----------

// 设置 ANTHROPIC_AUTH_TOKEN 时正确提取 api_key
#[test]
fn ExtractParams_AuthToken_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "sk-test-123",
            "ANTHROPIC_BASE_URL": "https://api.example.com",
            "ANTHROPIC_MODEL": "claude-sonnet-4-6"
        }
    });
    let params = extract_test_params(&config).expect("should extract params");
    assert_eq!(params.api_key, "sk-test-123");
    assert_eq!(params.url, "https://api.example.com/v1/messages");
    assert_eq!(params.model, "claude-sonnet-4-6");
}

// 设置 ANTHROPIC_API_KEY（无 AUTH_TOKEN）时回退提取 api_key
#[test]
fn ExtractParams_ApiKeyFallback_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_API_KEY": "sk-ant-fallback",
            "ANTHROPIC_BASE_URL": "https://api.anthropic.com"
        }
    });
    let params = extract_test_params(&config).expect("should extract params");
    assert_eq!(params.api_key, "sk-ant-fallback");
}

// ANTHROPIC_AUTH_TOKEN 优先于 ANTHROPIC_API_KEY
#[test]
fn ExtractParams_TokenPriority_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "token-primary",
            "ANTHROPIC_API_KEY": "key-secondary"
        }
    });
    let params = extract_test_params(&config).expect("should extract params");
    assert_eq!(params.api_key, "token-primary");
}

// env 中无 API Key 字段时返回 None
#[test]
fn ExtractParams_NoApiKey_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_BASE_URL": "https://api.anthropic.com"
        }
    });
    assert!(extract_test_params(&config).is_none(), "expected None when no api key");
}

// env 中 API Key 为空字符串时返回 None
#[test]
fn ExtractParams_EmptyApiKey_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": ""
        }
    });
    assert!(extract_test_params(&config).is_none(), "expected None when api key is empty");
}

// 无 ANTHROPIC_BASE_URL / ANTHROPIC_MODEL 时分别取默认 https://api.anthropic.com、claude-sonnet-4-6
#[test]
fn ExtractParams_DefaultBaseUrl_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "sk-test"
        }
    });
    let params = extract_test_params(&config).expect("should extract params");
    assert_eq!(params.url, "https://api.anthropic.com/v1/messages");
    assert_eq!(params.model, "claude-sonnet-4-6");
}

// ANTHROPIC_BASE_URL 尾部有斜杠时拼接 URL 正确去除
#[test]
fn ExtractParams_TrailingSlash_001() {
    let config = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "sk-test",
            "ANTHROPIC_BASE_URL": "https://api.example.com/"
        }
    });
    let params = extract_test_params(&config).expect("should extract params");
    assert_eq!(params.url, "https://api.example.com/v1/messages");
}

// settingsConfig 为空对象时返回 None
#[test]
fn ExtractParams_EmptyConfig_001() {
    let config = json!({});
    assert!(extract_test_params(&config).is_none(), "expected None for empty config");
}

// ---------- strip_core_env ----------

// 设置 6 个核心 env 后全部被剥离
#[test]
fn StripCoreEnv_AllSix_001() {
    let common = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "sk-common",
            "ANTHROPIC_BASE_URL": "https://common.example.com",
            "ANTHROPIC_MODEL": "claude-opus-4-7",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL": "haiku",
            "ANTHROPIC_DEFAULT_SONNET_MODEL": "sonnet",
            "ANTHROPIC_DEFAULT_OPUS_MODEL": "opus",
            "CLAUDE_CODE_SCROLL_SPEED": "5"
        },
        "permissions": { "allow": [], "deny": [] }
    });
    let result = strip_core_env(&common);
    let env = result.get("env").unwrap().as_object().unwrap();
    assert!(env.get("ANTHROPIC_AUTH_TOKEN").is_none(), "ANTHROPIC_AUTH_TOKEN should be stripped");
    assert!(env.get("ANTHROPIC_BASE_URL").is_none(), "ANTHROPIC_BASE_URL should be stripped");
    assert!(env.get("ANTHROPIC_MODEL").is_none(), "ANTHROPIC_MODEL should be stripped");
    assert!(env.get("ANTHROPIC_DEFAULT_HAIKU_MODEL").is_none(), "HAIKU should be stripped");
    assert!(env.get("ANTHROPIC_DEFAULT_SONNET_MODEL").is_none(), "SONNET should be stripped");
    assert!(env.get("ANTHROPIC_DEFAULT_OPUS_MODEL").is_none(), "OPUS should be stripped");
    assert_eq!(env.get("CLAUDE_CODE_SCROLL_SPEED").unwrap(), "5", "non-core env should remain");
}

// 设置非核心 env 时全部保留
#[test]
fn StripCoreEnv_NonCorePreserved_001() {
    let common = json!({
        "env": {
            "CLAUDE_CODE_SCROLL_SPEED": "5",
            "MY_CUSTOM_VAR": "hello"
        }
    });
    let result = strip_core_env(&common);
    let env = result.get("env").unwrap().as_object().unwrap();
    assert_eq!(env.len(), 2, "both non-core env vars should remain");
}

// env 为空对象时 strip_core_env 不报错
#[test]
fn StripCoreEnv_EmptyEnv_001() {
    let common = json!({ "env": {} });
    let result = strip_core_env(&common);
    assert_eq!(result, json!({ "env": {} }));
}

// 无 env 字段时 strip_core_env 原样返回
#[test]
fn StripCoreEnv_NoEnvField_001() {
    let common = json!({ "permissions": { "allow": [] } });
    let result = strip_core_env(&common);
    assert_eq!(result, common);
}

// ---------- strip_cc_state_fields ----------

// 4 个 Claude Code 状态字段同时存在时全部被剥离
#[test]
fn StripCcState_RemovesAllKnownKeys_01() {
    let settings = json!({
        "enabledPlugins": { "paper-tool@orczh": true },
        "disabledPlugins": { "foo@bar": true },
        "extraKnownMarketplaces": { "orczh-plugins": { "source": { "source": "directory", "path": "C:/x" } } },
        "hooks": { "PreToolUse": [] },
        "env": { "ANTHROPIC_MODEL": "glm-5" },
        "permissions": { "deny": ["WebSearch"] }
    });
    let result = strip_cc_state_fields(&settings);
    assert!(result.get("enabledPlugins").is_none(), "enabledPlugins should be stripped");
    assert!(result.get("disabledPlugins").is_none(), "disabledPlugins should be stripped");
    assert!(result.get("extraKnownMarketplaces").is_none(), "extraKnownMarketplaces should be stripped");
    assert!(result.get("hooks").is_none(), "hooks should be stripped");
    assert!(result.get("env").is_some(), "env should remain");
    assert!(result.get("permissions").is_some(), "permissions should remain");
}

// permissions、theme、attribution 等用户偏好字段保留不变；
// env / model 也不是 Claude Code 自管的状态键，必须原样保留
// 真值：providers.rs CC_STATE_KEYS 只有 enabledPlugins / disabledPlugins / extraKnownMarketplaces / hooks
#[test]
fn StripCcState_PreservesPermissions_03() {
    let settings = json!({
        "permissions": { "allow": ["Bash(ls:*)"], "deny": ["WebSearch"] },
        "theme": "dark",
        "attribution": { "commit": "Author <a@b.c>" },
        "statusLine": { "type": "command", "command": "echo hi" },
        "env": { "ANTHROPIC_MODEL": "glm-5", "MY_VAR": "1" },
        "model": "glm-5"
    });
    let result = strip_cc_state_fields(&settings);
    assert_eq!(result, settings, "non-state fields should be preserved verbatim");
}

// 非对象输入（数组、字符串、数字）原样返回，不报错
#[test]
fn StripCcState_NonObjectInput_05() {
    let arr = json!([1, 2, 3]);
    assert_eq!(strip_cc_state_fields(&arr), arr);

    let str_val = json!("hello");
    assert_eq!(strip_cc_state_fields(&str_val), str_val);

    let num = json!(42);
    assert_eq!(strip_cc_state_fields(&num), num);
}

// ---------- 导入合并场景 ----------

// 导入不覆盖 Provider 凭据（红线）：cc-switch 导入的 Provider 是物化配置，
// 凭据（ANTHROPIC_AUTH_TOKEN / ANTHROPIC_BASE_URL）必须留在 Provider 自己的覆盖层，
// 不得变成通用配置的共享默认值——否则改通用配置或对单个 Provider 关闭通用配置时凭据会丢/被换。
// 走 import_from_cc_switch 的真实归一化步骤（providers.rs）：
//   通用层 = strip_cc_state_fields(strip_core_env(common))；
//   Provider 覆盖层 = subtract_equal(provider, 通用层)（通用配置开启且 meta 未关闭时）；
//   生效 = resolve_effective。
// 真值来源：CORE_ENV_KEYS（6 个核心 env 不进通用层）+ 分层语义「覆盖层优先、关闭通用配置只剩覆盖层」。
//   - A：物化配置与通用配置逐字相同（最易被整体当成继承而丢凭据）
//   - B：自带与通用配置不同的凭据
#[test]
fn ImportMerge_PreserveApiKey_001() {
    // cc-switch 通用配置：含 API Key / BASE_URL 与非核心设置
    let cc_switch_common = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "key-A",
            "ANTHROPIC_BASE_URL": "https://a.example.com",
            "CLAUDE_CODE_SCROLL_SPEED": "5"
        },
        "permissions": { "allow": ["tool-a"], "deny": [] }
    });
    // Provider A：cc-switch 物化后的配置 = 通用配置原样（凭据与通用层逐字相同）
    let provider_a = cc_switch_common.clone();
    // Provider B：自带另一套凭据，其余与通用配置相同
    let provider_b = json!({
        "env": {
            "ANTHROPIC_AUTH_TOKEN": "key-B",
            "ANTHROPIC_BASE_URL": "https://b.example.com",
            "CLAUDE_CODE_SCROLL_SPEED": "5"
        },
        "permissions": { "allow": ["tool-a"], "deny": [] }
    });

    // ---- import_from_cc_switch 的归一化步骤 ----
    let common = CommonConfig {
        enabled: true,
        settings: strip_cc_state_fields(&strip_core_env(&cc_switch_common)),
    };
    let normalize = |settings: Value| {
        let overrides = subtract_equal(&settings, &common.settings).unwrap_or_else(|| json!({}));
        make_provider(
            overrides,
            Some(ProviderMeta {
                common_config_enabled: Some(true),
                ..Default::default()
            }),
        )
    };
    let imported_a = normalize(provider_a);
    let imported_b = normalize(provider_b);

    // 通用层不得持有任何 Provider 凭据（否则成为共享默认值）
    assert_eq!(
        common.settings,
        json!({
            "env": { "CLAUDE_CODE_SCROLL_SPEED": "5" },
            "permissions": { "allow": ["tool-a"], "deny": [] }
        }),
        "核心 env 必须在导入时从通用配置剥离"
    );

    // B：生效配置用自己的凭据，同时继承非核心设置
    assert_eq!(
        resolve_effective(&common, &imported_b),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "key-B",
                "ANTHROPIC_BASE_URL": "https://b.example.com",
                "CLAUDE_CODE_SCROLL_SPEED": "5"
            },
            "permissions": { "allow": ["tool-a"], "deny": [] }
        }),
        "Provider B 的凭据不得被通用配置替换"
    );

    // A：凭据与通用配置逐字相同，也必须留在 A 自己的覆盖层——
    // 对 A 关闭通用配置后生效配置仍带 A 的凭据（凭据不依赖通用层）
    let mut a_disabled = imported_a.clone();
    a_disabled.meta.as_mut().unwrap().common_config_enabled = Some(false);
    assert_eq!(
        resolve_effective(&common, &a_disabled),
        json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "key-A",
                "ANTHROPIC_BASE_URL": "https://a.example.com"
            }
        }),
        "Provider A 的凭据必须保留在自己的覆盖层，关闭通用配置后仍在"
    );
}

// ---------- 分层合并（schema v2） ----------

// 共享契约：与前端 tests/utils/provider-config.test.ts 消费同一份 fixture
#[test]
fn ConfigMerge_SharedFixtures_Resolve_001() {
    for c in merge_fixture().resolve {
        let common = CommonConfig {
            enabled: c.common_enabled,
            settings: c.common,
        };
        let provider = make_provider(c.overrides, c.meta);
        assert_eq!(
            resolve_effective(&common, &provider),
            c.effective,
            "resolve fixture failed: {}",
            c.name
        );
    }
}

#[test]
fn ConfigMerge_SharedFixtures_Diff_001() {
    for c in merge_fixture().diff {
        let overrides = subtract_equal(&c.effective, &c.common).unwrap_or_else(|| json!({}));
        assert_eq!(
            overrides, c.expected,
            "diff fixture failed: {}",
            c.name
        );
    }
}

// 状态字段不参与合成
#[test]
fn ConfigMerge_ResolveStripsStateFields_001() {
    let provider = make_provider(
        json!({ "enabledPlugins": { "x": true }, "env": { "A": "1" } }),
        None,
    );
    let common = CommonConfig {
        enabled: true,
        settings: json!({ "hooks": { "a": 1 }, "env": { "B": "2" } }),
    };
    assert_eq!(
        resolve_effective(&common, &provider),
        json!({ "env": { "A": "1", "B": "2" } })
    );
}

// 激活清理：删除上次托管、本次不存在的路径；保留用户独有键与状态字段
#[test]
fn ConfigMerge_ActivateCleanup_001() {
    let current = json!({
        "enabledPlugins": { "x": false },
        "env": { "OLD": "1", "USER_VAR": "keep" },
        "model": "user-model"
    });
    let effective = json!({
        "env": { "NEW": "2" },
        "model": "prov-model"
    });
    let stale = vec!["/env/OLD".to_string()];

    let merged = apply_effective_to_settings(&current, &effective, &stale);

    assert_eq!(
        merged["enabledPlugins"],
        json!({ "x": false }),
        "状态字段必须保留"
    );
    assert_eq!(merged["env"]["USER_VAR"], "keep", "用户独有键必须保留");
    assert!(merged["env"].get("OLD").is_none(), "上次托管键必须删除");
    assert_eq!(merged["env"]["NEW"], "2");
    assert_eq!(merged["model"], "prov-model", "Provider 覆盖用户现状");
}

// 数组路径按整段叶子清理
#[test]
fn ConfigMerge_ActivateCleanupArray_001() {
    let current = json!({ "permissions": { "allow": ["Bash(ls)"] } });
    let effective = json!({ "env": { "A": "1" } });
    let stale = vec!["/permissions/allow".to_string()];
    let merged = apply_effective_to_settings(&current, &effective, &stale);
    assert!(merged["permissions"].get("allow").is_none());
    assert_eq!(merged["env"]["A"], "1");
}

// 坏 JSON / 非对象根节点拒绝覆盖
#[test]
fn ConfigMerge_ParseSettings_001() {
    assert!(parse_settings_json("{ not json").is_err());
    assert!(parse_settings_json("[]").is_err());
    assert!(parse_settings_json("null").is_err());
    assert_eq!(parse_settings_json("{}").unwrap(), json!({}));
}

// 叶子路径与 JSON Pointer 转义
#[test]
fn ConfigMerge_LeafPaths_001() {
    let value = json!({
        "env": { "A": "1" },
        "permissions": { "allow": ["x"] },
        "a/b": { "c~d": true }
    });
    assert_eq!(
        leaf_paths(&value),
        vec![
            "/a~1b/c~0d".to_string(),
            "/env/A".to_string(),
            "/permissions/allow".to_string(),
        ]
    );

    let mut target = json!({ "a/b": { "c~d": true }, "x": 1 });
    assert!(delete_at_json_pointer(&mut target, "/a~1b/c~0d"));
    assert_eq!(target, json!({ "a/b": {}, "x": 1 }));
}

// 导入归一化：共享 fixture 覆盖的 subtract_equal 行为之外，
// 再验证「核心 env 不被通用配置默认值共享」的既有约束
#[test]
fn ConfigMerge_ImportKeepsProviderKeys_001() {
    let provider = json!({
        "env": { "ANTHROPIC_AUTH_TOKEN": "key-A", "ANTHROPIC_MODEL": "model-A" }
    });
    let common = strip_core_env(&json!({
        "env": { "ANTHROPIC_AUTH_TOKEN": "common-key", "ANTHROPIC_MODEL": "common-model" }
    }));
    // 核心 env 被剥离后，Provider 的所有键都成为显式覆盖
    assert_eq!(subtract_equal(&provider, &common).unwrap(), provider);
}

// settings.json 软链到 dotfiles 时，原子写入必须更新真实目标、保留链接
#[cfg(unix)]
#[test]
fn ConfigMerge_AtomicWritePreservesSymlink_001() {
    use std::os::unix::fs::symlink;

    let dir = std::env::temp_dir().join(format!(
        "cc-box-atomic-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("real.json");
    let link = dir.join("settings.json");
    std::fs::write(&target, "{\"old\":true}").unwrap();
    symlink(&target, &link).unwrap();

    write_file_atomic(&link, "{\"new\":true}").unwrap();

    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink(),
        "symlink must be preserved"
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        "{\"new\":true}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// 「打开用户配置」路径：始终指向 settings.json
#[test]
fn Provider_UserSettingsPath_001() {
    let path = crate::providers::claude_user_settings_path().unwrap();
    assert!(path.ends_with("settings.json"), "unexpected path: {}", path);
}

// 共享 fixture 走真实 migrate_config（而不只是 subtract_equal）
#[test]
fn ConfigMerge_MigrateConfigFixtures_001() {
    for c in merge_fixture().migration {
        let mut config = ProvidersConfig {
            schema_version: 1,
            providers: vec![make_provider(c.legacy, None)],
            common_config: CommonConfig {
                enabled: c.common_enabled,
                settings: c.common,
            },
            active_provider_id: None,
            applied_settings: AppliedSettings::default(),
        };

        assert!(migrate_config(&mut config), "should migrate: {}", c.name);
        assert_eq!(
            config.providers[0].settings_config, c.expected,
            "migrate_config fixture failed: {}",
            c.name
        );
        assert_eq!(config.schema_version, CURRENT_SCHEMA_VERSION);
        // 缺省 meta 显式化 true（原 ConfigMerge_MigrateConfig_001 独有断言）
        assert_eq!(
            config.providers[0].meta.as_ref().unwrap().common_config_enabled,
            Some(true),
            "migrate_config fixture failed: {}",
            c.name
        );
        // schemaVersion 守门：第二次不再迁移
        assert!(!migrate_config(&mut config), "should be idempotent: {}", c.name);
    }

    // fixture 没有「通用配置开启但该 Provider 自行关闭」的场景（原 ConfigMerge_MigrateConfig_001 独有）：
    // 此类 Provider 不做归一化，且已有 meta 的 false 不被改写
    let mut config = ProvidersConfig {
        schema_version: 1,
        providers: vec![make_provider(
            json!({ "env": { "M": "common" } }),
            Some(ProviderMeta {
                common_config_enabled: Some(false),
                ..Default::default()
            }),
        )],
        common_config: CommonConfig {
            enabled: true,
            settings: json!({ "env": { "M": "common" } }),
        },
        active_provider_id: None,
        applied_settings: AppliedSettings::default(),
    };
    assert!(migrate_config(&mut config));
    assert_eq!(
        config.providers[0].settings_config,
        json!({ "env": { "M": "common" } }),
        "自行关闭通用配置的 Provider 不归一化"
    );
    assert_eq!(
        config.providers[0].meta.as_ref().unwrap().common_config_enabled,
        Some(false)
    );
}

// 未知 meta 字段经反序列化/序列化不丢失（cc-switch 未来字段）
#[test]
fn Provider_MetaUnknownFieldsPreserved_001() {
    let meta: ProviderMeta = serde_json::from_value(json!({
        "commonConfigEnabled": true,
        "futureField": 123
    }))
    .unwrap();
    assert_eq!(meta.extra.get("futureField"), Some(&json!(123)));

    let out = serde_json::to_value(&meta).unwrap();
    assert_eq!(out["futureField"], json!(123));
    assert_eq!(out["commonConfigEnabled"], json!(true));
}

// 原子写保留目标文件权限（settings.json 常含 token，不能被 umask 放宽）
#[cfg(unix)]
#[test]
fn ConfigMerge_AtomicWritePreservesPermissions_001() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!(
        "cc-box-perm-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("settings.json");
    std::fs::write(&file, "{}").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();

    write_file_atomic(&file, "{\"a\":1}").unwrap();

    let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let _ = std::fs::remove_dir_all(&dir);
}

// 核心 env 空字符串视为未设置：不得覆盖通用配置的有效值
#[test]
fn ConfigMerge_ResolveStripsEmptyCoreEnv_001() {
    let provider = make_provider(
        json!({ "env": { "ANTHROPIC_AUTH_TOKEN": "", "ANTHROPIC_BASE_URL": "" } }),
        Some(ProviderMeta {
            common_config_enabled: Some(true),
            ..Default::default()
        }),
    );
    let common = CommonConfig {
        enabled: true,
        settings: json!({
            "env": {
                "ANTHROPIC_AUTH_TOKEN": "sk-common",
                "ANTHROPIC_BASE_URL": "https://common"
            }
        }),
    };
    assert_eq!(
        resolve_effective(&common, &provider),
        json!({ "env": {
            "ANTHROPIC_AUTH_TOKEN": "sk-common",
            "ANTHROPIC_BASE_URL": "https://common"
        } })
    );
}

// 拖动排序持久化：数组顺序不变、只有 sort_index 变化时，读取端必须按
// sort_index 升序返回（真值：update_provider_sort_order 只写下标不改数组顺序，
// get_providers_config 不排序会让重启后回到旧顺序 =「拖动未保存」）
#[test]
fn SortOrder_ReadSortsByIndex_001() {
    let mut config = ProvidersConfig {
        schema_version: CURRENT_SCHEMA_VERSION,
        providers: vec![
            { let mut p = make_provider(json!({}), None); p.id = "c".into(); p.sort_index = Some(2); p },
            { let mut p = make_provider(json!({}), None); p.id = "a".into(); p.sort_index = Some(0); p },
            { let mut p = make_provider(json!({}), None); p.id = "b".into(); p.sort_index = Some(1); p },
        ],
        common_config: CommonConfig::default(),
        active_provider_id: None,
        applied_settings: AppliedSettings::default(),
    };
    crate::providers::sort_providers_by_index(&mut config.providers);
    let ids: Vec<&str> = config.providers.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b", "c"], "读取必须按 sort_index 升序");
}

// 未设置 sort_index 的 Provider 排在已设置的后面，且彼此保持原有相对顺序（稳定）
#[test]
fn SortOrder_NoneLastStable_002() {
    let mut config = ProvidersConfig {
        schema_version: CURRENT_SCHEMA_VERSION,
        providers: vec![
            { let mut p = make_provider(json!({}), None); p.id = "i1".into(); p.sort_index = Some(1); p },
            { let mut p = make_provider(json!({}), None); p.id = "nA".into(); p.sort_index = None; p },
            { let mut p = make_provider(json!({}), None); p.id = "i0".into(); p.sort_index = Some(0); p },
            { let mut p = make_provider(json!({}), None); p.id = "nB".into(); p.sort_index = None; p },
        ],
        common_config: CommonConfig::default(),
        active_provider_id: None,
        applied_settings: AppliedSettings::default(),
    };
    crate::providers::sort_providers_by_index(&mut config.providers);
    let ids: Vec<&str> = config.providers.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, vec!["i0", "i1", "nA", "nB"], "无下标的排最后且保持稳定");
}

// 整包保存校验：Provider / 通用配置根节点非对象时拒绝
#[test]
fn Provider_ValidateConfig_001() {
    let mut config = ProvidersConfig {
        schema_version: CURRENT_SCHEMA_VERSION,
        providers: vec![make_provider(json!([1, 2]), None)],
        common_config: CommonConfig {
            enabled: false,
            settings: json!({}),
        },
        active_provider_id: None,
        applied_settings: AppliedSettings::default(),
    };
    assert!(crate::providers::validate_providers_config(&config).is_err());

    config.providers[0].settings_config = json!({});
    assert!(crate::providers::validate_providers_config(&config).is_ok());

    config.common_config.settings = json!(null);
    assert!(crate::providers::validate_providers_config(&config).is_err());
}

// meta 部分更新：其他字段与未知字段都必须保留
#[test]
fn Provider_MetaMergePreservesOtherFields_001() {
    let existing: ProviderMeta = serde_json::from_value(json!({
        "commonConfigEnabled": false,
        "commonConfigRemoved": ["/env/A"],
        "apiFormat": "anthropic",
        "futureField": 123
    }))
    .unwrap();

    let merged = merge_provider_meta(
        &Some(existing),
        ProviderMeta {
            common_config_enabled: Some(true),
            ..Default::default()
        },
    );

    assert_eq!(merged.common_config_enabled, Some(true));
    assert_eq!(
        merged.common_config_removed,
        Some(vec!["/env/A".to_string()])
    );
    assert_eq!(merged.api_format.as_deref(), Some("anthropic"));
    assert_eq!(merged.extra.get("futureField"), Some(&json!(123)));
}

// 目标文件不存在时，新建文件必须为 0600
#[cfg(unix)]
#[test]
fn ConfigMerge_AtomicWriteNewFilePermissions_001() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!(
        "cc-box-newperm-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("settings.json");

    write_file_atomic(&file, "{\"a\":1}").unwrap();

    let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    let _ = std::fs::remove_dir_all(&dir);
}
