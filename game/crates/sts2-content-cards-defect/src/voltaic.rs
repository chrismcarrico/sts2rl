// PORT-STATUS: done
//! `Voltaic` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Voltaic.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Voltaic : CardModel
// {
//     private const string _calculatedChannelsKey = "CalculatedChannels";
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Channeling),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(0m),
//         new CalculationExtraVar(1m),
//         new CalculatedVar("CalculatedChannels").WithMultiplier((CardModel card, Creature? _) => CombatManager.Instance.History.Entries.OfType<OrbChanneledEntry>().Count((OrbChanneledEntry e) => e.Actor.Player == card.Owner && e.Orb is LightningOrb))
//     });
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public Voltaic()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         int lightningChanneledCount = (int)((CalculatedVar)DynamicVars["CalculatedChannels"]).Calculate(cardPlay.Target);
//         for (int i = 0; i < lightningChanneledCount; i++)
//         {
//             await OrbCmd.Channel<LightningOrb>(choiceContext, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         RemoveKeyword(CardKeyword.Exhaust);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: history entries are filtered by the card owner's creature.

pub struct Voltaic;

impl Hooks<CardUid> for Voltaic {}

impl CardBehavior for Voltaic {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let lightning_channeled_count = vars::calculate_int(cx.g, me, Var::CalculatedChannels, play.target);
        for _ in 0..lightning_channeled_count {
            OrbCmd::channel(cx, cx.owner(me), OrbId::LightningOrb)?;
        }
        Ok(())
    }

    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        let n = g
            .history()
            .iter()
            .filter(|e| match &e.kind {
                // e.Actor.Player == card.Owner && e.Orb is LightningOrb
                HistoryKind::OrbChanneled { orb } => e.actor == Some(g.owner_creature(_me)) && *orb == OrbId::LightningOrb,
                _ => false,
            })
            .count();
        Dec::from_i32(n as i32)
    }
}
