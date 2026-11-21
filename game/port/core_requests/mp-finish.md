# Core requests: mp-finish (last 55 powers, 5 relics)

None. Everything in this group could be ported against the current engine.

Resolved here: request 1 of `mp-powers-misc-monsters.md` (per-player extra combat rewards). `HeistPower`
and `SwipePower` now call `run::add_extra_reward_for(g, Target.Player, ..)`, and `RoyaltiesPower` /
`ForbiddenGrimoirePower` call it with `Owner.Player`. The reward goes into the list of the player
it is pushed for, so a separate player field on `Reward::Gold` is not needed.
