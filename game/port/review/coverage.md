# Class coverage after a 3,000-run fuzz batch

Counted: card played, power applied, relic obtained, potion used, orb channelled, enchantment/affliction applied, monster move performed, encounter started, event visited. Build with `--features coverage` and run the `fuzz` example to regenerate.

Not exercised falls into: unplayable curses/statuses (the counter is "played"), multiplayer-only classes, pets and test monsters (never perform moves), and rare content a random agent did not reach in this batch (e.g. Corruption, Tunneler's normal encounter, The Future of Potions, a few character relics and potions).

```
coverage cards         522/ 577 exercised; never: Alchemize AscendersBane BadLuck BeaconOfHope BelieveInYou Burn ByrdonisEgg Clash Clumsy Coordinate Corruption CurseOfTheBell Dazed Debt Decay DemonicShield Disintegration Doubt EnergySurge FeedingFrenzy Flanking Folly GangUp GlimpseBeyond Greed Guilty HammerTime HuddleUp Ignition Infection Injury Intercept Knockdown LanternKey Largesse LegionOfBone Lift Mimic MindRot Normality PoorSleep Rally Regret Shame Sloth Sneaky Soot SpoilsMap TagTeam Tank Void WasteAway Wither Wound Writhe
coverage powers        240/ 257 exercised; never: BeaconOfHopePower CoordinatePower CorruptionPower CoveredPower FeedingFrenzyPower FlankingPower GravityPower GuardedPower HammerTimePower HelicalDartPower InterceptPower KnockdownPower LeadershipPower MagicBombPower SneakyPower TagTeamPower TankPower
coverage relics        278/ 296 exercised; never: BigHat Circlet EmotionChip FakeMerchantsRug HelicalDart MassiveScroll MiniRegent MiniatureTent OrangeDough PhilosophersStone PowerCell PunchDagger Regalite RingOfTheDrake RuinedHelmet UndyingSigil VitruvianMinion WongoCustomerAppreciationBadge
coverage potions        54/  63 exercised; never: BoneBrew CosmicConcoction EssenceOfDarkness FairyInABottle GhostInAJar KingsCourage PotOfGhouls PotionOfCapacity SoldiersStew
coverage orbs            5/   5 exercised; never: 
coverage enchantments   19/  22 exercised; never: Momentum SlumberingEssence Vigorous
coverage afflictions     7/   7 exercised; never: 
coverage monsters      106/ 119 exercised; never: Architect BigDummy Byrdpip FakeMerchantMonster MultiAttackMoveMonster OneHpMonster Osty PaelsLegion SingleAttackMoveMonster TenHpMonster TheAdversaryMkOne TheAdversaryMkThree TheAdversaryMkTwo
coverage encounters     84/  87 exercised; never: FakeMerchantEventEncounter TheArchitectEventEncounter TunnelerNormal
coverage events         65/  66 exercised; never: TheFutureOfPotions
3000 runs, 1127551 steps, 185 wins, 6 truncated, max floor 50, avg floor 8.7, 10 runs/s, 256.74 us/step
```
