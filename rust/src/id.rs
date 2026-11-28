use rand::RngCore;

/// 生成本地 id：前缀 + 8 位随机十六进制串（与 TS 版 genId 一致）
pub fn gen_id(prefix: &str) -> String {
    let mut bytes = [0u8; 4];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{prefix}_{}", hex(&bytes))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
