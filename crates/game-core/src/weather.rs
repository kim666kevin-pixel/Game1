use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherKind {
    Clear,
    Drought,
    Rainstorm,
    Frost,
    Gale,
    DenseFog,
    Hail,
}

impl Default for WeatherKind {
    fn default() -> Self {
        Self::Clear
    }
}

impl WeatherKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Clear => "晴朗",
            Self::Drought => "干旱",
            Self::Rainstorm => "暴雨",
            Self::Frost => "霜冻",
            Self::Gale => "大风",
            Self::DenseFog => "浓雾",
            Self::Hail => "冰雹",
        }
    }

    pub fn effect_desc(self) -> &'static str {
        match self {
            Self::Clear => "风调雨顺，农田按常规节奏生长",
            Self::Drought => "蒸发加剧（建蓄水池可无损防御）",
            Self::Rainstorm => "肥力略降但全地块补水，雨后菌菇 x3",
            Self::Frost => "常规菜生长略缓（防寒草棚可防御）",
            Self::Gale => "高茎作物略缓（防风林带可防御）",
            Self::DenseFog => "光照略减，适合草药与稀奇水产",
            Self::Hail => "需防寒草棚防御，成功后可收集冰晶",
        }
    }

    pub fn bonus_desc(self) -> &'static str {
        match self {
            Self::Clear => "基础平衡",
            Self::Drought => "向日葵/红薯售价 x2.0",
            Self::Rainstorm => "停雨后 5 分钟林下菌菇产出 x3",
            Self::Frost => "根茎类糖化暴击售价 x2.5",
            Self::Gale => "收获概率掉落珍奇鸟巢",
            Self::DenseFog => "纤维药草产量 +35%",
            Self::Hail => "有防寒草棚时收获掉落纯净冰晶",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherDefenseState {
    pub reservoir_built: bool,
    pub frost_shed_built: bool,
    pub windbreak_built: bool,
}

impl WeatherDefenseState {
    pub fn is_protected(&self, weather: WeatherKind) -> bool {
        match weather {
            WeatherKind::Clear | WeatherKind::Rainstorm | WeatherKind::DenseFog => true,
            WeatherKind::Drought => self.reservoir_built,
            WeatherKind::Frost | WeatherKind::Hail => self.frost_shed_built,
            WeatherKind::Gale => self.windbreak_built,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherState {
    pub current: WeatherKind,
    pub remaining_secs: f64,
    pub post_rain_mushroom_secs: f64,
    pub defenses: WeatherDefenseState,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            current: WeatherKind::Clear,
            remaining_secs: 360.0,
            post_rain_mushroom_secs: 0.0,
            defenses: WeatherDefenseState::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherViewDto {
    pub kind: WeatherKind,
    pub name: String,
    pub effect_desc: String,
    pub bonus_desc: String,
    pub remaining_secs: u32,
    pub protected: bool,
    pub post_rain_mushroom_secs: u32,
    pub reservoir_built: bool,
    pub frost_shed_built: bool,
    pub windbreak_built: bool,
}

impl WeatherState {
    pub fn to_view(&self) -> WeatherViewDto {
        WeatherViewDto {
            kind: self.current,
            name: self.current.name().to_string(),
            effect_desc: self.current.effect_desc().to_string(),
            bonus_desc: self.current.bonus_desc().to_string(),
            remaining_secs: self.remaining_secs.max(0.0).ceil() as u32,
            protected: self.defenses.is_protected(self.current),
            post_rain_mushroom_secs: self.post_rain_mushroom_secs.max(0.0).ceil() as u32,
            reservoir_built: self.defenses.reservoir_built,
            frost_shed_built: self.defenses.frost_shed_built,
            windbreak_built: self.defenses.windbreak_built,
        }
    }
}

pub const RESERVOIR_COST: u64 = 600;
pub const FROST_SHED_COST: u64 = 1_200;
pub const WINDBREAK_COST: u64 = 2_000;

/// Advances weather timer deterministically; returns event text on transition.
pub fn advance_weather(
    state: &mut WeatherState,
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Option<String> {
    if state.post_rain_mushroom_secs > 0.0 {
        state.post_rain_mushroom_secs = (state.post_rain_mushroom_secs - dt_secs).max(0.0);
    }

    state.remaining_secs -= dt_secs;
    if state.remaining_secs > 0.0 {
        return None;
    }

    let prev = state.current;
    if prev == WeatherKind::Rainstorm {
        state.post_rain_mushroom_secs = 300.0;
    }

    let roll = rng.next_u32() % 100;
    let next = if roll < 58 {
        WeatherKind::Clear
    } else {
        match rng.next_u32() % 6 {
            0 => WeatherKind::Drought,
            1 => WeatherKind::Rainstorm,
            2 => WeatherKind::Frost,
            3 => WeatherKind::Gale,
            4 => WeatherKind::DenseFog,
            _ => WeatherKind::Hail,
        }
    };

    state.current = next;
    state.remaining_secs = 300.0 + (rng.next_u32() % 181) as f64;

    if next != prev {
        if prev == WeatherKind::Rainstorm && next != WeatherKind::Rainstorm {
            Some(format!(
                "雨过天晴转「{}」，灌木林触发 5 分钟菌菇 x3 爆发",
                next.name()
            ))
        } else {
            Some(format!("气象变化: {}（{}）", next.name(), next.bonus_desc()))
        }
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand_core::SeedableRng;

    #[test]
    fn rainstorm_end_triggers_post_rain_mushroom_window() {
        let mut rng = ChaCha8Rng::from_seed([5u8; 32]);
        let mut state = WeatherState {
            current: WeatherKind::Rainstorm,
            remaining_secs: 10.0,
            post_rain_mushroom_secs: 0.0,
            defenses: WeatherDefenseState::default(),
        };
        let ev = advance_weather(&mut state, 15.0, &mut rng);
        assert!(ev.is_some());
        assert!(state.post_rain_mushroom_secs > 290.0);
    }

    #[test]
    fn defenses_protect_corresponding_extreme_weathers() {
        let mut def = WeatherDefenseState::default();
        assert!(!def.is_protected(WeatherKind::Drought));
        assert!(!def.is_protected(WeatherKind::Frost));
        assert!(!def.is_protected(WeatherKind::Hail));
        assert!(!def.is_protected(WeatherKind::Gale));

        def.reservoir_built = true;
        def.frost_shed_built = true;
        def.windbreak_built = true;
        assert!(def.is_protected(WeatherKind::Drought));
        assert!(def.is_protected(WeatherKind::Frost));
        assert!(def.is_protected(WeatherKind::Hail));
        assert!(def.is_protected(WeatherKind::Gale));
    }
}
