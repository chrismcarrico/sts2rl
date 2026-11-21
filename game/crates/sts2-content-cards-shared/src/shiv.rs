// PORT-STATUS: done
//! `Shiv` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Shiv.cs`
//
// Other overrides: TargetType, CanonicalTags, CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Shiv : CardModel
// {
//     public override TargetType TargetType
//     {
//         get
//         {
//             if (!HasFanOfKnives)
//             {
//                 return TargetType.AnyEnemy;
//             }
//             return TargetType.AllEnemies;
//         }
//     }
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag> { CardTag.Shiv };
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(4m, ValueProp.Move));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     private bool HasFanOfKnives
//     {
//         get
//         {
//             if (IsMutable && Owner != null)
//             {
//                 return Owner.Creature.HasPower<FanOfKnivesPower>();
//             }
//             return false;
//         }
//     }
//     public Shiv()
//         : base(0, CardType.Attack, CardRarity.Token, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         AttackCommand attackCommand = DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this);
//         if (HasFanOfKnives)
//         {
//             Creature lastEnemy = CombatState.HittableEnemies.LastOrDefault();
//             attackCommand = attackCommand.TargetingAllOpponents(CombatState).WithHitVfxNode((Creature _) => NShivThrowVfx.Create(Owner.Creature, lastEnemy, Colors.Green));
//         }
//         else
//         {
//             ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//             attackCommand = attackCommand.Targeting(cardPlay.Target).WithHitVfxNode((Creature t) => NShivThrowVfx.Create(Owner.Creature, t, Colors.Green));
//         }
//         if (Owner.Character is Silent)
//         {
//             attackCommand.WithAttackerAnim("Shiv", 0.2f);
//         }
//         await attackCommand.Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
//     public static async Task<CardModel?> CreateInHand(Player owner, ICombatState combatState)
//     {
//         return (await CreateInHand(owner, 1, combatState)).FirstOrDefault();
//     }
//     public static async Task<IEnumerable<CardModel>> CreateInHand(Player owner, int count, ICombatState combatState)
//     {
//         if (count == 0)
//         {
//             return Array.Empty<CardModel>();
//         }
//         if (CombatManager.Instance.IsOverOrEnding)
//         {
//             return Array.Empty<CardModel>();
//         }
//         List<CardModel> shivs = new List<CardModel>();
//         for (int i = 0; i < count; i++)
//         {
//             shivs.Add(combatState.CreateCard<Shiv>(owner));
//         }
//         await CardPileCmd.AddGeneratedCardsToCombat(shivs, PileType.Hand, owner);
//         return shivs;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Shiv;

/// `HasFanOfKnives`
fn has_fan_of_knives(g: &Game, me: CardUid) -> bool {
    // `Owner.Creature.HasPower<FanOfKnivesPower>()`: this card's owner
    g.in_combat() && g.has_power(g.owner_creature(me), PowerId::FanOfKnivesPower)
}

impl Hooks<CardUid> for Shiv {}

// `Shiv.CreateInHand` (static) is used by other packages; they keep it in their own
// `helpers_<pkg>.rs` (see `port/core_requests/silent.md`, `shiv-create-in-hand`).
impl CardBehavior for Shiv {
    fn target_type(&self, g: &Game, me: CardUid) -> TargetType {
        if !has_fan_of_knives(g, me) {
            return TargetType::AnyEnemy;
        }
        TargetType::AllEnemies
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let mut attack_command = DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me);
        if has_fan_of_knives(cx.g, me) {
            attack_command = attack_command.targeting_all_opponents(cx.g);
        } else {
            let target = play.target.expect("cardPlay.Target");
            attack_command = attack_command.targeting(cx.g, target);
        }
        attack_command.execute(cx)?;
        Ok(())
    }
}
