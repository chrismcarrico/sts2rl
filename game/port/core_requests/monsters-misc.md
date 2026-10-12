# Core requests: monsters-misc

All requests are closed: `event::enter_combat_with` passes `BattlewornDummyEventEncounter`'s `Setting` into
`Combat::encounter_state` (read back from `cx.run().last_encounter_state`), and `EncounterBehavior::gold_reward_range`
carries `FakeMerchantEventEncounter`'s 300 gold.
