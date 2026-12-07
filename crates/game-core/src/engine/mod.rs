pub(crate) mod prelude;

pub mod dispatch_e1;
pub mod dispatch_e2;
pub mod dispatch_e3;
pub mod dispatch_e4;
pub mod dispatch_e5;
pub mod dispatch_e6;
pub mod panels;
pub mod prestige_bus;
pub mod tick;

use self::prelude::*;

impl GameEngine {
    pub fn apply_command(&mut self, cmd: GameCommand) -> CommandResult {
        let before = self.coin_f64();
        let res = self.apply_command_inner(cmd);
        let after = self.coin_f64();
        if after > before {
            self.lifetime_coins_earned += after - before;
        }
        res
    }

    pub(crate) fn apply_command_inner(&mut self, cmd: GameCommand) -> CommandResult {
        let mut ok = true;
        let finish = |engine: &mut Self, ok: bool, message: String| -> CommandResult {
            engine.check_inspirations();
            CommandResult {
                ok,
                message,
                hud: engine.hud_summary(),
            }
        };

        let cmd = match self.dispatch_e1(cmd, &mut ok) {
            Ok(msg) => return finish(self, ok, msg),
            Err(cmd) => cmd,
        };
        let cmd = match self.dispatch_e2(cmd, &mut ok) {
            Ok(msg) => return finish(self, ok, msg),
            Err(cmd) => cmd,
        };
        let cmd = match self.dispatch_e3(cmd, &mut ok) {
            Ok(msg) => return finish(self, ok, msg),
            Err(cmd) => cmd,
        };
        let cmd = match self.dispatch_e4(cmd, &mut ok) {
            Ok(msg) => return finish(self, ok, msg),
            Err(cmd) => cmd,
        };
        let cmd = match self.dispatch_e5(cmd, &mut ok) {
            Ok(msg) => return finish(self, ok, msg),
            Err(cmd) => cmd,
        };
        match self.dispatch_e6(cmd, &mut ok) {
            Ok(msg) => finish(self, ok, msg),
            Err(_) => finish(self, false, "未知指令".to_string()),
        }
    }
}
