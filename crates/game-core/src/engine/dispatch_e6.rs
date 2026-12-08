use super::prelude::*;

impl GameEngine {
    pub(crate) fn dispatch_e6(&mut self, cmd: GameCommand, ok_out: &mut bool) -> Result<String, GameCommand> {
        let mut ok = *ok_out;
        let message = match cmd {
            GameCommand::EnterEra6 => {
                if self.era6.unlocked {
                    ok = false;
                    "已进入时代 6：人类文明".to_string()
                } else if !self.era5.progression.electrification_charter_completed {
                    ok = false;
                    "需先完成时代 5【万国工业博览会与电气化宪章】才可迈入时代 6".to_string()
                } else {
                    let pounds = self.era5.treasury_pounds.to_f64_clamped();
                    let converted = (pounds / 1000.0)
                        .min(ERA6_STARTING_CREDITS_CAP)
                        .max(200.0);
                    self.era6.unlocked = true;
                    // 启动全球信用点绝不计入 era6_total_credits_earned 解锁门槛
                    self.era6.add_starting_credits(converted);
                    let orchard_units = self.era1_orchard_carbon_units();
                    self.era6.sync_metrics(orchard_units);
                    let msg = format!(
                        "正式迈入时代 6【人类文明】！按 1000:1 兑换启动全球信用点 {:.0}，100 全球专家与算力线程就位！",
                        converted
                    );
                    self.push_event(msg.clone(), Some("fx_unlock"));
                    push_chronicle(
                        &mut self.chronicles,
                        ChronicleEntry {
                            ts_ms: self.last_tick_ms,
                            era: 6,
                            tag: "era_start".to_string(),
                            text: "时代 6·人类文明：全球电网与核聚变时代启幕，100 专家与算力线程集结，开启碳中和与算力跃迁。".to_string(),
                        },
                    );
                    advance_lineages_for_era(
                        &mut self.companion_lineages,
                        6,
                        self.last_tick_ms,
                        &mut self.chronicles,
                    );
                    msg
                }
            }
            GameCommand::AllocateEra6Workforce { node_id, delta } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.allocate_workforce(&node_id, delta) {
                        Ok(cnt) => format!("时代 6 线程「{node_id}」当前分配 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::FillEra6Workforce { node_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.fill_workforce(&node_id) {
                        Ok(cnt) => format!("时代 6 线程「{node_id}」已满编 {cnt} 单位"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReclaimEra6IdleWorkforce => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let count = self.era6.reclaim_idle_workforce();
                    format!("已回收时代 6 线程分配 {count} 单位")
                }
            }
            GameCommand::ApplyEra6WorkforcePreset { preset_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.apply_workforce_preset(&preset_id) {
                        Ok(name) => format!("已应用时代 6 线程预设「{name}」"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra6PowerPlant { plant_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.build_power_plant(&plant_id) {
                        Ok(name) => {
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            let msg = format!("建成「{name}」，全球电网装机扩容并新增 15 专家/线程上限");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::BuildEra6CarbonCaptureTower => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.build_carbon_capture_tower() {
                        Ok(cnt) => {
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("建成第 {cnt} 座【碳捕捉塔】，全球净碳排进一步压降")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ElectrifyEra6LegacyFactory => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.electrify_legacy_factory() {
                        Ok(cnt) => {
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("第 {cnt} 座旧时代重厂完成全面电气化，升级为超级工厂")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UpgradeEra6ComputeCenter => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let orchard_units = self.era1_orchard_carbon_units();
                    match self.era6.upgrade_compute_center(orchard_units) {
                        Ok((tier, name)) => {
                            let msg = format!("全球计算中心升级至 {tier} 阶【{name}】！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ConfigureEra6ScriptSlot {
                slot_idx,
                enabled,
                condition,
                action,
                subroutine_id,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let topics = self.era6.unlock_metrics.info_ai_topics_completed;
                    match self.era6.grid_compute.configure_script_slot(
                        slot_idx,
                        enabled,
                        condition,
                        action,
                        subroutine_id,
                        topics,
                    ) {
                        Ok(()) => format!("嵌套脚本槽位 #{slot_idx} 已更新"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra6AiOptimizer { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let topics = self.era6.unlock_metrics.info_ai_topics_completed;
                    match self.era6.grid_compute.toggle_ai_optimizer(enabled, topics) {
                        Ok(state) => {
                            if state {
                                "AI 自动优化器已启动：全局算力与脚本调度进入峰值态".to_string()
                            } else {
                                "AI 自动优化器已暂停".to_string()
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusSynchronousWarp => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_synchronous_warp() {
                        Ok(msg) => {
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusQuantumOverclock => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_quantum_overclock() {
                        Ok(msg) => {
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusGeneLosslessFusion => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_gene_lossless_fusion() {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusOrbitalStrike => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.activate_orbital_strike() {
                        Ok(msg) => msg,
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::Era6FocusDecodeSignal => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.decode_alien_signal_instant() {
                        Ok(cnt) => format!("奇点脉冲秒译异界神秘信号！累计已破译 {cnt} 条"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M2)
            GameCommand::SetEra6WarehouseAutoLock { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    self.era6.bank_warehouse.auto_lock_materials = enabled;
                    format!(
                        "全球大仓自动锁留奇观/实验原料已{}",
                        if enabled { "开启" } else { "关闭" }
                    )
                }
            }
            GameCommand::SellAllEra6Overflow => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let no_comm = self.era6.prestige_timelines.has_active_rule("no_commerce");
                    match self.era6.bank_warehouse.sell_all_overflow(no_comm) {
                        Ok((credits, qty)) => {
                            self.era6.add_credits(credits);
                            format!("全球大仓一键售出 {qty} 份非滞销溢出品，入账 {credits:.0} 全球信用点")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra6InterestRate { rate_pct } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.bank_warehouse.set_base_interest_rate(rate_pct) {
                        Ok(r) => format!("全球央行基准利率调整为 {r:.1}%"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::OpenEra6Derivative {
                derivative_id,
                is_long,
                leverage,
                margin_credits,
                take_profit_pct,
                stop_loss_pct,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let no_comm = self.era6.prestige_timelines.has_active_rule("no_commerce");
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self.era6.bank_warehouse.open_derivative(
                        &derivative_id,
                        is_long,
                        leverage,
                        margin_credits,
                        take_profit_pct,
                        stop_loss_pct,
                        cur,
                        no_comm,
                    ) {
                        Ok((id, debit)) => {
                            self.era6.spend_credits(debit);
                            format!("已开立衍生品仓位 #{id}（保证金 {debit:.0} 信用点，{leverage}x）")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CloseEra6Derivative { position_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.bank_warehouse.close_derivative(position_id) {
                        Ok((principal, net_profit, profitable)) => {
                            // 本金返还不计入 era6_total_credits_earned 解锁门槛
                            self.era6.add_starting_credits(principal);
                            if net_profit > 0.0 {
                                self.era6.add_credits(net_profit);
                            }
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            if profitable {
                                format!("衍生品仓位 #{position_id} 盈利平仓：净赚 {net_profit:.0} 信用点")
                            } else {
                                format!("衍生品仓位 #{position_id} 平仓结算，返还本金 {principal:.0}")
                            }
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetEra6QuantRule {
                enabled,
                derivative_id,
                buy_below_pct,
                sell_above_pct,
                margin_per_trade,
                leverage,
                margin_pct_of_credits,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.set_bank_quant_rule(DerivativeQuantRule {
                        enabled,
                        derivative_id,
                        buy_below_pct,
                        sell_above_pct,
                        margin_per_trade,
                        leverage,
                        margin_pct_of_credits,
                    }) {
                        Ok(()) => format!(
                            "高频衍生品量化策略已{}",
                            if enabled { "启用" } else { "暂停" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ExpandEra6VerticalFarm => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self.era6.farm_university.expand_vertical_farm(cur) {
                        Ok((layers, cost)) => {
                            self.era6.spend_credits(cost);
                            self.era6.expand_workforce_capacity(20);
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("摩天垂直生态农场扩建至第 {layers}/100 层")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra6GeneFusion { crop_id, affix_ids } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut lossless = self.era6.gene_lossless_fusion_ready;
                    match self
                        .era6
                        .farm_university
                        .start_gene_fusion(&crop_id, affix_ids, &mut lossless)
                    {
                        Ok((name, secs)) => {
                            self.era6.gene_lossless_fusion_ready = lossless;
                            format!("启动未来基因超级作物「{name}」融合培育（预计 {secs}s）")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra6GeneFusion => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.farm_university.claim_gene_fusion() {
                        Ok((cid, cname, cnt)) => {
                            self.era6.bank_warehouse.add_good(
                                &cid,
                                &cname,
                                "super_crop",
                                8_000.0,
                                5,
                            );
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("成功培育未来基因超级作物「{cname}」（累计 {cnt} 批），时代 2 料理/酒窖同步 ×5！")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StartEra6FrontierTopic { topic_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let mut rp = self.era6.research_points;
                    match self
                        .era6
                        .farm_university
                        .start_frontier_topic(&topic_id, cur, &mut rp)
                    {
                        Ok((name, cost)) => {
                            self.era6.research_points = rp;
                            self.era6.spend_credits(cost);
                            format!("跨学科大学城启动前沿课题「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M3)
            GameCommand::ToggleEra6Challenge {
                challenge_id,
                selected,
            } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self
                        .era6
                        .prestige_timelines
                        .toggle_challenge_selection(&challenge_id, selected)
                    {
                        Ok(()) => format!(
                            "星级挑战「{challenge_id}」已{}（将在下次【文明纪元重演】时锁定生效）",
                            if selected { "预约下轮" } else { "取消预约" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra6GeneNode { node_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut genes = self.era6.civilization_genes;
                    match self
                        .era6
                        .prestige_timelines
                        .unlock_gene_node(&node_id, &mut genes)
                    {
                        Ok((name, lv)) => {
                            self.era6.civilization_genes = genes;
                            format!("文明基因树节点「{name}」升级至 Lv.{lv}")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ReincarnateEra6 { doctrine_id } => {
                match self.execute_era6_reincarnation(&doctrine_id) {
                    Ok(msg) => msg,
                    Err(err) => {
                        ok = false;
                        err
                    }
                }
            }
            GameCommand::StartEra6SubTimeline { slot, doctrine_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let tl_unlocked = self
                        .era6
                        .unlocked_tabs()
                        .iter()
                        .any(|t| t == "timelines_multiverse");
                    let gates = self.era6.secondary_gates();
                    let mut genes = self.era6.civilization_genes;
                    match self.era6.prestige_timelines.start_sub_timeline(
                        slot,
                        &doctrine_id,
                        &mut genes,
                        tl_unlocked,
                        gates.timeline_slot_3_ready,
                        gates.timeline_slot_4_ready,
                    ) {
                        Ok(msg) => {
                            self.era6.civilization_genes = genes;
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::StopEra6SubTimeline { slot } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.prestige_timelines.stop_sub_timeline(slot) {
                        Ok(()) => format!("子时间线 #{slot} 已暂停挂机"),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            // Era 6 (M4)
            GameCommand::PassEra6Covenant { covenant_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut sp = self.era6.soft_power;
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self.era6.council_forces.pass_covenant(&covenant_id, &mut sp, cur) {
                        Ok((name, cost)) => {
                            self.era6.soft_power = sp;
                            self.era6.spend_credits(cost);
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("联合国全球理事会全票通过公约「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::EquipEra6Covenant { covenant_id, equip } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.council_forces.equip_covenant(&covenant_id, equip) {
                        Ok(()) => format!(
                            "全球公约「{covenant_id}」已{}",
                            if equip { "激活生效" } else { "卸下" }
                        ),
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::RecruitEra6DefenseUnit { unit_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let cost_mult = self.era6.farm_university.wonder_army_cost_multiplier();
                    match self.era6.council_forces.recruit_unit(&unit_id, cur, cost_mult) {
                        Ok((name, cost)) => {
                            self.era6.spend_credits(cost);
                            format!("已编组现代立体兵种「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra6ExpeditionPush { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    self.era6.council_forces.expedition_push_enabled = enabled;
                    format!(
                        "150 关禁区立体远征自动推进已{}",
                        if enabled { "启动" } else { "暂停" }
                    )
                }
            }
            GameCommand::CollectEra6ExpeditionRewards => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let credits = self.era6.council_forces.collect_expedition_rewards();
                    if credits <= 0.0 {
                        ok = false;
                        "当前暂无待领取的禁区远征战利品".to_string()
                    } else {
                        self.era6.add_credits(credits);
                        format!("领取禁区远征战利品：{credits:.0} 全球信用点")
                    }
                }
            }
            // Era 6 (M5)
            GameCommand::StartEra6WonderStage { wonder_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let cost_mult = self.era6.farm_university.wonder_army_cost_multiplier();
                    let final_ready = self.era6.secondary_gates().final_wonders_ready;
                    match self.era6.wonders_spark.start_wonder_stage(
                        &wonder_id,
                        cur,
                        cost_mult,
                        final_ready,
                    ) {
                        Ok((name, stage, cost)) => {
                            self.era6.spend_credits(cost);
                            let msg = format!("动工世界奇观「{name}」第 {stage}/10 阶段");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ToggleEra6AutoContinueWonders { enabled } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    self.era6.wonders_spark.auto_continue_wonders = enabled;
                    format!(
                        "奇观与火种塔自动续建已{}",
                        if enabled { "开启" } else { "关闭" }
                    )
                }
            }
            GameCommand::StartEra6SparkTowerStage => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let cur = self.era6.global_credits.to_f64_clamped();
                    let cost_mult = self.era6.farm_university.wonder_army_cost_multiplier();
                    match self.era6.wonders_spark.start_spark_tower_stage(cur, cost_mult) {
                        Ok((stage, cost)) => {
                            self.era6.spend_credits(cost);
                            let msg = format!("动工终极奇观【文明火种塔】第 {stage}/12 阶段");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::DecodeEra6MultiverseCoord { coord_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut pulse = self.era6.singularity_pulse;
                    let sigs = self.era6.signals_decoded;
                    match self
                        .era6
                        .wonders_spark
                        .decode_multiverse_coord(&coord_id, &mut pulse, sigs)
                    {
                        Ok(name) => {
                            self.era6.singularity_pulse = pulse;
                            let msg = format!("深空射电阵列破译异界坐标「{name}」！");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UnlockEra6Tech { tech_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let mut rp = self.era6.research_points;
                    let mut cp = self.era6.culture_points;
                    let mut fl = self.era6.grid_compute.flops_reserve;
                    let cur = self.era6.global_credits.to_f64_clamped();
                    match self
                        .era6
                        .progression
                        .unlock_tech(&tech_id, &mut rp, &mut cp, &mut fl, cur)
                    {
                        Ok((name, cost)) => {
                            self.era6.research_points = rp;
                            self.era6.culture_points = cp;
                            self.era6.grid_compute.flops_reserve = fl;
                            self.era6.spend_credits(cost);
                            let orchard_units = self.era1_orchard_carbon_units();
                            self.era6.sync_metrics(orchard_units);
                            format!("研发时代 6 前沿科技「{name}」")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::ClaimEra6Milestone { milestone_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let orchard_units = self.era1_orchard_carbon_units();
                    let metrics = self.era6.milestone_metrics(orchard_units);
                    match self.era6.progression.claim_milestone(&milestone_id, &metrics) {
                        Ok((name, reward)) => {
                            self.era6.add_credits(reward);
                            format!("领取时代 6 里程碑「{name}」，奖励 {reward:.0} 全球信用点")
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::UseEra6Clue { clue_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    match self.era6.progression.use_clue(&clue_id) {
                        Ok((msg, overflow_c, overflow_f)) => {
                            if overflow_c > 0.0 {
                                self.era6.add_credits(overflow_c);
                            }
                            if overflow_f > 0.0 {
                                self.era6.grid_compute.flops_reserve += overflow_f;
                            }
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra6Trial { trial_id } => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let total_wonders = self.era5.wonders.completed_wonders_count()
                        + self.era6.wonders_spark.completed_new_wonders_count();
                    match self.era6.progression.complete_trial(
                        &trial_id,
                        self.era6.grid_compute.zero_carbon_utopia_active,
                        self.era6.grid_compute.compute_tier,
                        self.era6.grid_compute.ai_optimizer_enabled,
                        self.era6.workforce.total_capacity,
                        self.era6.council_forces.max_stage_cleared,
                        total_wonders,
                    ) {
                        Ok((name, title)) => {
                            let msg = format!("通关时代 6 终极试炼「{name}」！获颁永久称号【{title}】");
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::CompleteEra6SparkEndgame => {
                if !self.era6.unlocked {
                    ok = false;
                    "尚未解锁时代 6".to_string()
                } else {
                    let orchard_units = self.era1_orchard_carbon_units();
                    let era5_wonders = self.era5.wonders.completed_wonders_count();
                    self.era6
                        .sync_metrics_with_era5_wonders(orchard_units, era5_wonders);
                    let total_wonders =
                        era5_wonders + self.era6.wonders_spark.completed_new_wonders_count();
                    match self.era6.progression.complete_spark_endgame(
                        self.era6.workforce.total_capacity,
                        self.era6.council_forces.max_stage_cleared,
                        self.era6.council_forces.has_multiverse_full_coords,
                        total_wonders,
                        self.era6.prestige_timelines.completed_challenges_count(),
                        self.era6.wonders_spark.spark_tower.completed_stages,
                    ) {
                        Ok(()) => {
                            self.era6.wonders_spark.multiverse_gateway_active = true;
                            self.era6.sync_metrics_with_era5_wonders(orchard_units, era5_wonders);
                            let msg = "【文明火种塔】12 阶段封顶落成！第二阶段【多元宇宙跃迁接口】正式点亮！".to_string();
                            self.push_event(msg.clone(), Some("fx_unlock"));
                            push_chronicle(
                                &mut self.chronicles,
                                ChronicleEntry {
                                    ts_ms: self.last_tick_ms,
                                    era: 6,
                                    tag: "endgame".to_string(),
                                    text: "时代 6·人类文明收官：【文明火种塔】封顶，点亮修仙/魔法/机甲/科幻多元宇宙跃迁接口！".to_string(),
                                },
                            );
                            msg
                        }
                        Err(err) => {
                            ok = false;
                            err
                        }
                    }
                }
            }
            GameCommand::SetFocusSensorMode { mode } => {
                self.focus_sensor_mode = mode;
                match mode {
                    FocusSensorMode::Pomodoro => {
                        self.focus_energy = self.focus_energy.max(POMODORO_STEADY_FOCUS_PCT);
                        "专注传感器已切换至番茄钟稳态模式（工作期恒定 75% 心流）".to_string()
                    }
                    FocusSensorMode::Standard => {
                        self.focus_buffer_secs = FOCUS_DECAY_BUFFER_SECS;
                        self.focus_idle_secs = 0.0;
                        "专注传感器已切换至标准心流惯性模式".to_string()
                    }
                }
            }
            other => return Err(other),
        };
        *ok_out = ok;
        Ok(message)
    }
}
