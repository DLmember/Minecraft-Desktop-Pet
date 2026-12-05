use base64::Engine;
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct FetchedSkin {
    pub name: String,
    pub skin_path: String,
    pub cape_path: String,
    pub arm_model: String,
    pub legacy: bool,
}

#[derive(Deserialize)]
struct AccountResp {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct ProfileResp {
    name: Option<String>,
    #[serde(default)]
    properties: Vec<ProfileProp>,
}

#[derive(Deserialize)]
struct ProfileProp {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct TexturesPayload {
    textures: TexturesMap,
}

#[derive(Deserialize)]
struct TexturesMap {
    #[serde(rename = "SKIN")]
    skin: Option<SkinTex>,
    #[serde(rename = "CAPE")]
    cape: Option<CapeTex>,
}

#[derive(Deserialize)]
struct SkinTex {
    url: String,
    metadata: Option<SkinMeta>,
}

#[derive(Deserialize)]
struct SkinMeta {
    model: Option<String>,
}

#[derive(Deserialize)]
struct CapeTex {
    url: String,
}

fn is_official_texture_url(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    match rest {
        Some(r) => r.starts_with("textures.minecraft.net/texture/"),
        None => false,
    }
}

pub fn validate_identity(input: &str) -> Result<(String, bool), String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("请输入正版玩家名称或 UUID".into());
    }
    let compact: String = trimmed.chars().filter(|&c| c != '-').collect();
    let is_uuid = compact.len() == 32
        && compact.bytes().all(|b| b.is_ascii_hexdigit())
        && (trimmed.len() == 32
            || (trimmed.len() == 36
                && trimmed.as_bytes()[8] == b'-'
                && trimmed.as_bytes()[13] == b'-'
                && trimmed.as_bytes()[18] == b'-'
                && trimmed.as_bytes()[23] == b'-'));
    if is_uuid {
        return Ok((compact.to_ascii_lowercase(), true));
    }
    if trimmed.len() <= 16
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Ok((trimmed.to_string(), false));
    }
    Err("请输入 Java 版用户名（字母/数字/下划线，≤16位）或 UUID".into())
}

pub fn fetch_mojang_skin(input: &str, profile_dir: &Path) -> Result<FetchedSkin, String> {
    let (id, is_uuid) = validate_identity(input)?;
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .user_agent("MinecraftDesktopPet/2.6.1")
        .build()
        .new_agent();

    let (uuid, mut name) = if is_uuid {
        (id, input.trim().to_string())
    } else {
        let url = format!("https://api.mojang.com/users/profiles/minecraft/{id}");
        let mut resp = agent.get(&url).call().map_err(|e| match e {
            ureq::Error::StatusCode(404 | 204) => {
                "没有找到该正版 Java 版 ID，请检查用户名或 UUID".into()
            }
            other => format!("官方账号服务连接失败：{other}"),
        })?;
        let text = resp
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("读取账号信息失败：{e}"))?;
        let acc: AccountResp =
            serde_json::from_str(&text).map_err(|e| format!("解析账号信息失败：{e}"))?;
        (acc.id, acc.name)
    };

    let profile_url = format!("https://sessionserver.mojang.com/session/minecraft/profile/{uuid}");
    let mut prof_resp = agent
        .get(&profile_url)
        .call()
        .map_err(|e| format!("读取玩家档案失败：{e}"))?;
    let prof_text = prof_resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("读取玩家档案响应失败：{e}"))?;
    let profile: ProfileResp =
        serde_json::from_str(&prof_text).map_err(|e| format!("解析玩家档案失败：{e}"))?;
    if let Some(n) = profile.name {
        if !n.is_empty() {
            name = n;
        }
    }

    let tex_b64 = profile
        .properties
        .into_iter()
        .find(|p| p.name == "textures")
        .map(|p| p.value)
        .ok_or_else(|| "该账号没有可用的皮肤资料".to_string())?;
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(tex_b64.trim())
        .map_err(|e| format!("解码纹理数据失败：{e}"))?;
    let payload: TexturesPayload =
        serde_json::from_slice(&decoded).map_err(|e| format!("解析纹理 JSON 失败：{e}"))?;

    let skin_tex = payload
        .textures
        .skin
        .ok_or_else(|| "该账号未设置自定义皮肤".to_string())?;
    if !is_official_texture_url(&skin_tex.url) {
        return Err("皮肤地址不是官方纹理服务".into());
    }

    let skin_bytes = agent
        .get(&skin_tex.url)
        .call()
        .map_err(|e| format!("下载皮肤失败：{e}"))?
        .body_mut()
        .read_to_vec()
        .map_err(|e| format!("读取皮肤图片失败：{e}"))?;
    let img = image::load_from_memory(&skin_bytes)
        .map_err(|e| format!("皮肤 PNG 校验失败：{e}"))?;
    let legacy = img.height() * 2 == img.width();
    let slim = skin_tex
        .metadata
        .and_then(|m| m.model)
        .map(|m| m == "slim")
        .unwrap_or(false);
    let arm_model = if slim && !legacy { "slim" } else { "classic" }.to_string();

    let skin_dest = profile_dir.join("skin.png");
    crate::settings::atomic_write(&skin_dest, &skin_bytes)?;

    let mut cape_path = String::new();
    if let Some(cape_tex) = payload.textures.cape {
        if is_official_texture_url(&cape_tex.url) {
            if let Ok(mut resp) = agent.get(&cape_tex.url).call() {
                if let Ok(cape_bytes) = resp.body_mut().read_to_vec() {
                    if image::load_from_memory(&cape_bytes).is_ok() {
                        let cape_dest = profile_dir.join("cape.png");
                        if crate::settings::atomic_write(&cape_dest, &cape_bytes).is_ok() {
                            cape_path = cape_dest.to_string_lossy().into_owned();
                        }
                    }
                }
            }
        }
    }

    Ok(FetchedSkin {
        name,
        skin_path: skin_dest.to_string_lossy().into_owned(),
        cape_path,
        arm_model,
        legacy,
    })
}
