use anyhow::{Result, bail};
use ppmap_core::GameProfile;
use std::collections::HashMap;

pub const INTL_METADATA_SLOT: u64 = 0x54d9360;
pub const INTL_TYPE_TABLE_SLOT: u64 = 0x54d9388;
pub const INTL_FIELD_MASK: u32 = 0x698ab0f2;
pub const INTL_STATIC_OFFSET_MIN: u32 = 0x100000;
pub const INTL_TYPE_TABLE_BASE: u64 = 0x18f4ed4;

pub const DOM_METADATA_SLOT: u64 = 0x54dad78;
pub const DOM_TYPE_TABLE_SLOT: u64 = 0x54dada0;
pub const DOM_FIELD_MASK: u32 = 0x1eddc48c;
pub const DOM_TYPE_MASK: u64 = 0x3d99aa0d45114c2b;
pub const DOM_TYPE_TABLE_BASE: u64 = 0x3251d84;

pub const TYPE_TABLE_COUNT: usize = 0xf156;
pub const PTR_MASK: u64 = (1u64 << 55) - 1;

pub mod type_idx {
    pub const CORE: usize = 2436;
    pub const ENTITY_DATA: usize = 35044;
    pub const PLAYER_SYNC: usize = 29948;
    pub const FAST_DATA: usize = 4254;
    pub const TREE_INFO: usize = 30402;
    pub const CAMERA: usize = 1674;
    pub const TRANSFORM: usize = 20515;
    pub const ENTITY_ROOT: usize = 20733;
    pub const STAMINA: usize = 14758;
    pub const TGRID_CTRL: usize = 15415;
    pub const LCFISH: usize = 1466;
    pub const LCFISH_MOVE: usize = 22648;
    pub const CODEX_DATA: usize = 38755;
    pub const CODEX_CREATURE_DATA: usize = 36663;
}

#[derive(Debug, Clone)]
pub struct ModuleInfo {
    pub base: u64,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct MemoryRegion {
    pub base: u64,
    pub size: usize,
    pub state: u32,
    pub protect: u32,
}

pub trait ProcessMemory {
    fn pid(&self) -> u32;
    fn read_bytes(&self, addr: u64, size: usize) -> Result<Vec<u8>>;
    fn modules(&self) -> Result<Vec<ModuleInfo>>;
    fn regions(&self) -> Result<Vec<MemoryRegion>>;

    fn u64(&self, addr: u64) -> Result<u64> {
        let b = self.read_bytes(addr, 8)?;
        Ok(u64::from_le_bytes(b[..8].try_into().unwrap()))
    }

    fn u32(&self, addr: u64) -> Result<u32> {
        let b = self.read_bytes(addr, 4)?;
        Ok(u32::from_le_bytes(b[..4].try_into().unwrap()))
    }

    fn i32(&self, addr: u64) -> Result<i32> {
        let b = self.read_bytes(addr, 4)?;
        Ok(i32::from_le_bytes(b[..4].try_into().unwrap()))
    }

    fn f64(&self, addr: u64) -> Result<f64> {
        let b = self.read_bytes(addr, 8)?;
        Ok(f64::from_le_bytes(b[..8].try_into().unwrap()))
    }

    fn vec3(&self, addr: u64) -> Result<[f32; 3]> {
        let b = self.read_bytes(addr, 12)?;
        Ok([
            f32::from_le_bytes(b[0..4].try_into().unwrap()),
            f32::from_le_bytes(b[4..8].try_into().unwrap()),
            f32::from_le_bytes(b[8..12].try_into().unwrap()),
        ])
    }

    fn csharp_string(&self, str_ptr: u64) -> Option<String> {
        if str_ptr == 0 {
            return None;
        }
        let len = self.u32(str_ptr + 16).ok()? as usize;
        if len == 0 || len > 4096 {
            return None;
        }
        let raw = self.read_bytes(str_ptr + 20, len * 2).ok()?;
        let utf16: Vec<u16> = raw
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(String::from_utf16_lossy(&utf16))
    }

    /// Single-pass 4MB-chunk scan of managed heap regions for one or more Il2CppClass pointers.
    fn scan_heap_classes(&self, targets: &[u64]) -> Result<HashMap<u64, Vec<u64>>> {
        let mut unique: Vec<u64> = targets.iter().copied().filter(|&p| p != 0).collect();
        unique.sort_unstable();
        unique.dedup();
        let mut hits: HashMap<u64, Vec<u64>> = unique.iter().map(|&t| (t, Vec::new())).collect();
        if unique.is_empty() {
            return Ok(hits);
        }
        let lo = unique[0];
        let hi = *unique.last().unwrap();
        let single = (unique.len() == 1).then_some(unique[0]);

        const CHUNK: usize = 4 * 1024 * 1024;
        for region in self.regions()? {
            if !(0x700_0000_0000..0x800_0000_0000).contains(&region.base) {
                continue;
            }
            if region.state != 0x1000 || (region.protect & 0x100) != 0 {
                continue;
            }
            if !matches!(region.protect & 0xff, 2 | 4 | 8) {
                continue;
            }
            let mut off = 0usize;
            while off < region.size {
                let addr = region.base + off as u64;
                let n = CHUNK.min(region.size - off);
                off += n;
                let Ok(buf) = self.read_bytes(addr, n) else {
                    continue;
                };
                let align = ((8 - (addr & 7)) & 7) as usize;
                if buf.len() <= align + 8 {
                    continue;
                }
                let slice = &buf[align..];
                for (i, word_bytes) in slice.chunks_exact(8).enumerate() {
                    let w = u64::from_le_bytes(word_bytes.try_into().unwrap());
                    if w < lo || w > hi {
                        continue;
                    }
                    let hit_addr = addr + align as u64 + (i * 8) as u64;
                    if let Some(t) = single {
                        if w == t {
                            hits.get_mut(&t).unwrap().push(hit_addr);
                        }
                    } else if unique.binary_search(&w).is_ok() {
                        hits.get_mut(&w).unwrap().push(hit_addr);
                    }
                }
            }
        }
        Ok(hits)
    }
}

#[derive(Debug, Clone)]
pub struct FieldInfo {
    pub name: String,
    pub offset: u32,
    pub is_static: bool,
}

#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub ptr: u64,
    pub type_index: i64,
    pub fields: Vec<FieldInfo>,
}

impl ClassInfo {
    pub fn field_offset(&self, name: &str) -> Option<u32> {
        self.fields
            .iter()
            .find(|f| !f.is_static && f.name == name)
            .map(|f| f.offset)
    }
}

pub struct Il2CppReader<'a, M: ProcessMemory> {
    pub mem: &'a M,
    pub game_assembly_base: u64,
    pub game_assembly_path: String,
    pub intl: bool,
    pub metadata: u64,
    pub table: u64,
    pub element_size_offset: u64,
    classes: Vec<u64>,
    cls_cache: HashMap<u64, ClassInfo>,
}

impl<'a, M: ProcessMemory> Il2CppReader<'a, M> {
    pub fn new(mem: &'a M, profile: GameProfile) -> Result<Self> {
        let modules = mem.modules()?;
        let ga = modules
            .into_iter()
            .find(|m| m.path.to_ascii_lowercase().ends_with("gameassembly.dll"))
            .ok_or_else(|| anyhow::anyhow!("GameAssembly.dll not found in game process"))?;

        let (intl, metadata, table) = match profile {
            GameProfile::International => (
                true,
                mem.u64(ga.base + INTL_METADATA_SLOT)?,
                mem.u64(ga.base + INTL_TYPE_TABLE_SLOT)?,
            ),
            GameProfile::Domestic => (
                false,
                mem.u64(ga.base + DOM_METADATA_SLOT)?,
                mem.u64(ga.base + DOM_TYPE_TABLE_SLOT)?,
            ),
            GameProfile::Auto => {
                let dm = mem.u64(ga.base + DOM_METADATA_SLOT).unwrap_or(0);
                let dt = mem.u64(ga.base + DOM_TYPE_TABLE_SLOT).unwrap_or(0);
                if dm != 0 && dt != 0 {
                    (false, dm, dt)
                } else {
                    (
                        true,
                        mem.u64(ga.base + INTL_METADATA_SLOT)?,
                        mem.u64(ga.base + INTL_TYPE_TABLE_SLOT)?,
                    )
                }
            }
        };

        if metadata == 0 || table == 0 {
            bail!("failed to resolve IL2CPP metadata/type table pointers");
        }

        let raw_table = mem.read_bytes(table, TYPE_TABLE_COUNT * 8)?;
        let classes: Vec<u64> = raw_table
            .chunks_exact(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
            .collect();

        Ok(Self {
            mem,
            game_assembly_base: ga.base,
            game_assembly_path: ga.path,
            intl,
            metadata,
            table,
            element_size_offset: if intl { 0x11c } else { 0x116 },
            classes,
            cls_cache: HashMap::new(),
        })
    }

    pub fn klass(&self, idx: usize) -> u64 {
        self.classes.get(idx).copied().unwrap_or(0)
    }

    fn read_tagged_string(&self, raw: u64) -> String {
        if raw == 0 {
            return String::new();
        }
        if (raw >> 63) != 0 {
            return format!("<symbol:0x{raw:x}>");
        }
        if self.intl {
            let ptr = raw & ((1u64 << 48) - 1);
            if let Ok(data) = self.mem.read_bytes(ptr, 128) {
                let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
                if let Ok(s) = std::str::from_utf8(&data[..end])
                    && !s.is_empty()
                    && s.len() <= 120
                    && s.chars().all(|c| (c as u32) >= 32 && c as u32 != 127)
                {
                    return s.to_string();
                }
            }
            return format!("<unresolved:0x{raw:x}>");
        }
        let size = (raw >> 55) as usize;
        let ptr = raw & PTR_MASK;
        if size == 0 {
            if let Ok(data) = self.mem.read_bytes(ptr, 128) {
                let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
                return String::from_utf8_lossy(&data[..end]).into_owned();
            }
        } else if size <= 512
            && let Ok(data) = self.mem.read_bytes(ptr, size)
        {
            return String::from_utf8_lossy(&data).into_owned();
        }
        format!("<unresolved:0x{raw:x}>")
    }

    pub fn class_info(&mut self, ptr: u64) -> Result<&ClassInfo> {
        if ptr == 0 {
            bail!("null class pointer");
        }
        if !self.cls_cache.contains_key(&ptr) {
            let b = self.mem.read_bytes(ptr, 0x128)?;
            let q = |off: usize| u64::from_le_bytes(b[off..off + 8].try_into().unwrap());
            let u16_at = |off: usize| u16::from_le_bytes(b[off..off + 2].try_into().unwrap());

            let tdef = q(0xb8);
            let base = if self.intl {
                INTL_TYPE_TABLE_BASE
            } else {
                DOM_TYPE_TABLE_BASE
            };
            let type_index = ((tdef as i128) - (self.metadata as i128) - (base as i128)) as i64 / 92;
            let (field_count, fields_ptr) = if self.intl {
                (u16_at(0x116) as usize, q(0x60))
            } else {
                (u16_at(0x118) as usize, q(0x68))
            };

            let mut fields = Vec::new();
            if fields_ptr != 0 && field_count < 2000 {
                let raw_fields = self.mem.read_bytes(fields_ptr, field_count * 32)?;
                for i in 0..field_count {
                    let fb = &raw_fields[i * 32..(i + 1) * 32];
                    let raw_name = u64::from_le_bytes(fb[8..16].try_into().unwrap());
                    let raw_name_dom = u64::from_le_bytes(fb[16..24].try_into().unwrap());
                    let raw_off = u32::from_le_bytes(fb[24..28].try_into().unwrap());
                    if self.intl {
                        let offset = raw_off ^ INTL_FIELD_MASK;
                        fields.push(FieldInfo {
                            name: self.read_tagged_string(raw_name),
                            offset,
                            is_static: offset >= INTL_STATIC_OFFSET_MIN,
                        });
                    } else {
                        let offset = raw_off ^ DOM_FIELD_MASK;
                        fields.push(FieldInfo {
                            name: self.read_tagged_string(raw_name_dom),
                            offset,
                            is_static: offset >= INTL_STATIC_OFFSET_MIN,
                        });
                    }
                }
            }

            self.cls_cache.insert(
                ptr,
                ClassInfo {
                    ptr,
                    type_index,
                    fields,
                },
            );
        }
        Ok(self.cls_cache.get(&ptr).unwrap())
    }
}

pub fn decode_domestic_field_offset(encoded: u32) -> u32 {
    encoded ^ DOM_FIELD_MASK
}

pub fn decode_intl_field_offset(encoded: u32) -> u32 {
    encoded ^ INTL_FIELD_MASK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_offset_roundtrip() {
        assert_eq!(decode_domestic_field_offset(0x18c ^ DOM_FIELD_MASK), 0x18c);
        assert_eq!(decode_intl_field_offset(0x60 ^ INTL_FIELD_MASK), 0x60);
    }
}
