// PORT-STATUS: done
//! `SovereignBlade` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SovereignBlade.cs`
//
// Hooks overridden in C#: AfterCardChangedPiles
// Other overrides: ExtraRunAssetPaths, TargetType, GainsBlock, CanonicalKeywords, OnPlay, OnUpgrade, AfterCloned, AfterDowngraded, AfterTransformedFrom
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SovereignBlade : CardModel
// {
//     private const int _baseDamage = 10;
//     private const string _sovereignBladeSfx = "event:/sfx/characters/regent/regent_sovereign_blade";
//     private decimal _currentDamage = 10m;
//     private decimal _currentRepeats = 1m;
//     private bool _createdThroughForge;
//     protected override IEnumerable<string> ExtraRunAssetPaths => NSovereignBladeVfx.AssetPaths;
//     public override TargetType TargetType
//     {
//         get
//         {
//             if (!HasSeekingEdge)
//             {
//                 return TargetType.AnyEnemy;
//             }
//             return TargetType.AllEnemies;
//         }
//     }
//     public override bool GainsBlock => GetOwnerParryAmount(this) > 0m;
//     private decimal CurrentDamage
//     {
//         get
//         {
//             return _currentDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _currentDamage = value;
//         }
//     }
//     private decimal CurrentRepeats
//     {
//         get
//         {
//             return _currentRepeats;
//         }
//         set
//         {
//             AssertMutable();
//             _currentRepeats = value;
//         }
//     }
//     public bool CreatedThroughForge
//     {
//         get
//         {
//             return _createdThroughForge;
//         }
//         set
//         {
//             AssertMutable();
//             _createdThroughForge = value;
//         }
//     }
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[5]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedBlockVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? _) => GetOwnerParryAmount(card)),
//         new RepeatVar(1)
//     });
//     private bool HasSeekingEdge
//     {
//         get
//         {
//             if (IsMutable && Owner != null)
//             {
//                 return Owner.Creature.HasPower<SeekingEdgePower>();
//             }
//             return false;
//         }
//     }
//     public SovereignBlade()
//         : base(2, CardType.Attack, CardRarity.Token, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         string animName = ((Owner.Character is Regent) ? "sovereignBladeTrigger" : "Cast");
//         float delay = ((Owner.Character is Regent) ? 0.25f : Owner.Character.CastAnimDelay);
//         AttackCommand attackCommand = DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).WithHitCount(DynamicVars.Repeat.IntValue)
//             .WithAttackerAnim(animName, delay)
//             .WithAttackerFx(null, "event:/sfx/characters/regent/regent_sovereign_blade");
//         if (HasSeekingEdge)
//         {
//             attackCommand = attackCommand.TargetingAllOpponents(CombatState).BeforeDamage(() =>
//             {
//                 IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//                 if (hittableEnemies.Count <= 0)
//                 {
//                     return Task.CompletedTask;
//                 }
//                 NSovereignBladeVfx vfxNode = GetVfxNode(Owner, this);
//                 NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(hittableEnemies[0]);
//                 if (vfxNode != null && nCreature != null)
//                 {
//                     vfxNode.Attack(nCreature.VfxSpawnPosition);
//                 }
//                 return Task.CompletedTask;
//             }).WithHitFx("vfx/vfx_giant_horizontal_slash", null, "slash_attack.mp3");
//         }
//         else
//         {
//             ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//             attackCommand = attackCommand.Targeting(cardPlay.Target).BeforeDamage(() =>
//             {
//                 NSovereignBladeVfx vfxNode = GetVfxNode(Owner, this);
//                 NCreature nCreature = NCombatRoom.Instance?.GetCreatureNode(cardPlay.Target);
//                 if (vfxNode != null && nCreature != null)
//                 {
//                     vfxNode.Attack(nCreature.VfxSpawnPosition);
//                 }
//                 return Task.CompletedTask;
//             }).WithHitVfxNode(NBigSlashVfx.Create)
//                 .WithHitVfxNode(NBigSlashImpactVfx.Create);
//         }
//         await attackCommand.Execute(choiceContext);
//         if (GetOwnerParryAmount(this) > 0m)
//         {
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.CalculatedBlock.Calculate(cardPlay.Target), DynamicVars.CalculatedBlock.Props, cardPlay);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
//     protected override void AfterCloned()
//     {
//         base.AfterCloned();
//         CreatedThroughForge = false;
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue = CurrentDamage;
//         DynamicVars.Repeat.BaseValue = CurrentRepeats;
//     }
//     public override void AfterTransformedFrom()
//     {
//         RemoveSovereignBladeNode();
//     }
//     public override Task AfterCardChangedPiles(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         if ((!CreatedThroughForge && oldPileType == PileType.None) || oldPileType == PileType.Exhaust)
//         {
//             ForgeCmd.PlayCombatRoomForgeVfx(Owner, this);
//         }
//         if (card.Pile.Type == PileType.Exhaust)
//         {
//             RemoveSovereignBladeNode();
//         }
//         return Task.CompletedTask;
//     }
//     public void AddDamage(decimal amount)
//     {
//         DynamicVars.Damage.BaseValue += amount;
//         CurrentDamage = DynamicVars.Damage.BaseValue;
//     }
//     public void SetRepeats(decimal amount)
//     {
//         DynamicVars.Repeat.BaseValue = amount;
//         CurrentRepeats = DynamicVars.Repeat.BaseValue;
//     }
//     public static NSovereignBladeVfx? GetVfxNode(Player player, CardModel card)
//     {
//         CardModel originalCard = card.DupeOf ?? card;
//         return (NCombatRoom.Instance?.GetCreatureNode(player.Creature))?.GetChildren().OfType<NSovereignBladeVfx>().FirstOrDefault((NSovereignBladeVfx b) => b.Card == originalCard);
//     }
//     private void RemoveSovereignBladeNode()
//     {
//         GetVfxNode(Owner, this)?.RemoveSovereignBlade();
//     }
//     private static decimal GetOwnerParryAmount(CardModel card)
//     {
//         if (!card.IsMutable)
//         {
//             return 0m;
//         }
//         if (card.Owner == null)
//         {
//             return 0m;
//         }
//         if (card.Pile == null)
//         {
//             return 0m;
//         }
//         if (!card.Pile.IsCombatPile)
//         {
//             return 0m;
//         }
//         return card.Owner.Creature.GetPowerAmount<ParryPower>();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SovereignBlade;

/// `_baseDamage`
const BASE_DAMAGE: i32 = 10;
/// Whether `_currentDamage` has been written (`AddDamage` ran); until then it is its initialiser, 10.
/// The value itself is the card's `dec_state`.
pub const HAS_CURRENT_DAMAGE: usize = 0;

/// `HasSeekingEdge`
fn has_seeking_edge(g: &Game, me: CardUid) -> bool {
    // `Owner.Creature.HasPower<SeekingEdgePower>()`: this card's owner
    g.in_combat() && g.has_power(g.owner_creature(me), PowerId::SeekingEdgePower)
}

/// `GetOwnerParryAmount(card)`
fn get_owner_parry_amount(g: &Game, card: CardUid) -> Dec {
    if !g.card(card).pile.is_combat_pile() {
        return Dec::ZERO;
    }
    Dec::from_i32(g.power_amount(g.owner_creature(card), PowerId::ParryPower))
}

// DROPPED(AfterCardChangedPiles): only plays the forge VFX and removes the blade's VFX node.
// DROPPED: `CreatedThroughForge` (read only by that hook), `AfterCloned` (resets it),
// `AfterTransformedFrom`, `GetVfxNode`, `RemoveSovereignBladeNode` (presentation).
// `SetRepeats` has no callers, so `_currentRepeats` is always its initialiser 1: the table-driven
// downgrade already restores `Repeat` to 1.
impl Hooks<CardUid> for SovereignBlade {}

impl CardBehavior for SovereignBlade {
    fn target_type(&self, g: &Game, me: CardUid) -> TargetType {
        if !has_seeking_edge(g, me) {
            return TargetType::AnyEnemy;
        }
        TargetType::AllEnemies
    }
    fn gains_block(&self, g: &Game, me: CardUid) -> bool {
        get_owner_parry_amount(g, me) > Dec::ZERO
    }
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        get_owner_parry_amount(g, me)
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let (damage, repeat) = {
            let c = cx.card(me);
            (c.var(Var::Damage), c.var_int(Var::Repeat))
        };
        let mut attack_command = DamageCmd::attack(damage).from_card(me).with_hit_count(repeat);
        if has_seeking_edge(cx.g, me) {
            attack_command = attack_command.targeting_all_opponents(cx.g);
        } else {
            let target = play.target.expect("cardPlay.Target");
            attack_command = attack_command.targeting(cx.g, target);
        }
        attack_command.execute(cx)?;
        if get_owner_parry_amount(cx.g, me) > Dec::ZERO {
            let amount = vars::calculate(cx.g, me, Var::CalculatedBlock, play.target);
            let props = cx.card(me).var_def(Var::CalculatedBlock).props;
            let p = cx.owner_creature(me);
            CreatureCmd::gain_block(cx, p, amount, props, Some(play))?;
        }
        Ok(())
    }
    fn after_downgraded(&self, g: &mut Game, me: CardUid) {
        let c = g.card_mut(me);
        let current_damage = if c.state[HAS_CURRENT_DAMAGE] != 0 { c.dec_state } else { Dec::from_i32(BASE_DAMAGE) };
        c.set_var(Var::Damage, current_damage);
    }
    /// `AddDamage(amount)` + `AfterForged()` (the latter only raises a UI event).
    fn on_forged(&self, g: &mut Game, me: CardUid, amount: Dec) {
        let c = g.card_mut(me);
        c.add_var(Var::Damage, amount);
        c.dec_state = c.var(Var::Damage);
        c.state[HAS_CURRENT_DAMAGE] = 1;
    }
    /// `CreatedThroughForge = true`: presentation only (see above).
    fn on_created_through_forge(&self, _g: &mut Game, _me: CardUid) {}
}
