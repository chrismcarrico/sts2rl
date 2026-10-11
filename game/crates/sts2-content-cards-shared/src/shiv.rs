// PORT-STATUS: stub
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

impl Hooks<CardUid> for Shiv {}

impl CardBehavior for Shiv {
    fn ported(&self) -> bool {
        false
    }
}
