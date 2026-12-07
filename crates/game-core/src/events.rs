use rand_chacha::ChaCha8Rng;
use rand_core::RngCore;
use serde::{Deserialize, Serialize};

use crate::weather::WeatherKind;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TravelerDef {
    pub id: String,
    pub name: String,
    pub intro: String,
    pub choice_a_label: String,
    pub choice_b_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingTraveler {
    pub id: String,
    pub name: String,
    pub intro: String,
    pub choice_a_label: String,
    pub choice_b_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherGuessState {
    pub current_proverb: String,
    pub hint_weather: WeatherKind,
    pub guessed_weather: Option<WeatherKind>,
    pub wins: u64,
    pub streak: u32,
    pub total_guesses: u64,
}

impl Default for WeatherGuessState {
    fn default() -> Self {
        Self {
            current_proverb: proverb_for_weather(WeatherKind::Rainstorm).to_string(),
            hint_weather: WeatherKind::Rainstorm,
            guessed_weather: None,
            wins: 0,
            streak: 0,
            total_guesses: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EventsState {
    pub traveler_cooldown_secs: f64,
    pub pending_traveler: Option<PendingTraveler>,
    pub travelers_hosted: u64,
    pub guess: WeatherGuessState,
}

impl Default for EventsState {
    fn default() -> Self {
        Self {
            traveler_cooldown_secs: 600.0,
            pending_traveler: None,
            travelers_hosted: 0,
            guess: WeatherGuessState::default(),
        }
    }
}

pub fn default_travelers() -> Vec<TravelerDef> {
    let raw = [
        ("old_farmer", "经验老农", "老农路过田埂，指点土壤墒情。", "请教耕作 (+120 铜钱)", "赠以茶水 (+120s 沙漏)"),
        ("herb_merchant", "采药郎中", "背篓郎中想换取几株田间草药。", "直接售卖 (+180 铜钱)", "换取丹方 (+150s 沙漏)"),
        ("wandering_angler", "云游钓客", "钓客见你溪畔渔获颇丰，愿切磋钓技。", "讨教甩竿 (+150 铜钱)", "赠饵结交 (+180s 沙漏)"),
        ("smith_apprentice", "铁匠学徒", "学徒背着铁砧经过，愿帮忙磨利农具。", "打磨农具 (+140 铜钱)", "淬火秘法 (+140s 沙漏)"),
        ("botanist", "植物学者", "学者正在记录各地良种与昆虫生态。", "交流育种 (+160 铜钱)", "赠予标本 (+160s 沙漏)"),
        ("weather_seer", "观云老道", "老道仰观天象，袖中藏有几句农谚。", "问卜晴雨 (+150 铜钱)", "求取符水 (+200s 沙漏)"),
        ("curio_collector", "奇货行商", "行商走南闯北，专收各类稀奇物件。", "议价交易 (+260 铜钱)", "换取沙漏 (+180s 沙漏)"),
        ("tea_master", "茶道行者", "行者闻到晒茶清香，驻足品评一番。", "切磋茶艺 (+170 铜钱)", "留茶悟道 (+190s 沙漏)"),
    ];
    raw.into_iter()
        .map(|(id, name, intro, choice_a, choice_b)| TravelerDef {
            id: id.to_string(),
            name: name.to_string(),
            intro: intro.to_string(),
            choice_a_label: choice_a.to_string(),
            choice_b_label: choice_b.to_string(),
        })
        .collect()
}

pub fn proverb_for_weather(kind: WeatherKind) -> &'static str {
    match kind {
        WeatherKind::Clear => "朝霞不出门，晚霞行千里（天象偏晴）",
        WeatherKind::Drought => "久晴西风起，燥热难落雨（谨防干旱）",
        WeatherKind::Rainstorm => "燕子低飞蛇过道，大雨不久就来到（暴雨将至）",
        WeatherKind::Frost => "夜晴无云北风凉，黎明草叶必凝霜（注意霜冻）",
        WeatherKind::Gale => "天边黑云滚如车，狂风骤起树枝斜（大风预警）",
        WeatherKind::DenseFog => "夜静湿重无风吹，清晨十里白茫茫（浓雾弥漫）",
        WeatherKind::Hail => "黑云翻墨雷声闷，云冷冰粒砸瓦盆（防备冰雹）",
    }
}

pub fn weather_from_str(s: &str) -> Option<WeatherKind> {
    match s {
        "clear" => Some(WeatherKind::Clear),
        "drought" => Some(WeatherKind::Drought),
        "rainstorm" => Some(WeatherKind::Rainstorm),
        "frost" => Some(WeatherKind::Frost),
        "gale" => Some(WeatherKind::Gale),
        "dense_fog" => Some(WeatherKind::DenseFog),
        "hail" => Some(WeatherKind::Hail),
        _ => None,
    }
}

pub fn advance_events(
    state: &mut EventsState,
    travelers: &[TravelerDef],
    dt_secs: f64,
    rng: &mut ChaCha8Rng,
) -> Option<String> {
    if state.pending_traveler.is_some() {
        return None;
    }
    state.traveler_cooldown_secs -= dt_secs;
    if state.traveler_cooldown_secs > 0.0 {
        return None;
    }
    let chosen = &travelers[(rng.next_u32() as usize) % travelers.len()];
    state.pending_traveler = Some(PendingTraveler {
        id: chosen.id.clone(),
        name: chosen.name.clone(),
        intro: chosen.intro.clone(),
        choice_a_label: chosen.choice_a_label.clone(),
        choice_b_label: chosen.choice_b_label.clone(),
    });
    state.traveler_cooldown_secs = 1800.0 + (rng.next_u32() % 1801) as f64;
    Some(format!("过路旅人来访: {} — {}", chosen.name, chosen.intro))
}

pub fn settle_weather_guess(
    guess: &mut WeatherGuessState,
    actual: WeatherKind,
    rng: &mut ChaCha8Rng,
) -> Option<(bool, u64, f64)> {
    let result = if let Some(picked) = guess.guessed_weather.take() {
        guess.total_guesses += 1;
        if picked == actual {
            guess.wins += 1;
            guess.streak += 1;
            let coins = 120 + (guess.streak as u64) * 40;
            Some((true, coins, 90.0))
        } else {
            guess.streak = 0;
            Some((false, 25, 0.0))
        }
    } else {
        None
    };

    let next_hint = match rng.next_u32() % 7 {
        0 => WeatherKind::Clear,
        1 => WeatherKind::Drought,
        2 => WeatherKind::Rainstorm,
        3 => WeatherKind::Frost,
        4 => WeatherKind::Gale,
        5 => WeatherKind::DenseFog,
        _ => WeatherKind::Hail,
    };
    guess.hint_weather = next_hint;
    guess.current_proverb = proverb_for_weather(next_hint).to_string();
    result
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventsPanelDto {
    pub pending_traveler: Option<PendingTraveler>,
    pub travelers_hosted: u64,
    pub next_traveler_secs: u32,
    pub current_proverb: String,
    pub guessed_weather_name: Option<String>,
    pub wins: u64,
    pub streak: u32,
    pub total_guesses: u64,
}

#[cfg(test)]
mod tests {
    use rand_core::SeedableRng;

    use super::*;

    #[test]
    fn events_spawn_travelers_and_settle_weather_guesses() {
        let travelers = default_travelers();
        assert_eq!(travelers.len(), 8);

        let mut state = EventsState {
            traveler_cooldown_secs: 5.0,
            ..Default::default()
        };
        let mut rng = ChaCha8Rng::from_seed([6u8; 32]);
        let ev = advance_events(&mut state, &travelers, 10.0, &mut rng);
        assert!(ev.is_some());
        assert!(state.pending_traveler.is_some());

        state.guess.guessed_weather = Some(WeatherKind::Rainstorm);
        let res = settle_weather_guess(&mut state.guess, WeatherKind::Rainstorm, &mut rng).unwrap();
        assert!(res.0);
        assert!(res.1 >= 160);
    }
}
