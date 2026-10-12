// PORT-STATUS: done
//! `TouchOfOrobas` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TouchOfOrobas.cs`
//
// Other overrides: Rarity, AfterCloned, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TouchOfOrobas : RelicModel
// {
//     private const string _starterRelicKey = "StarterRelic";
//     private const string _upgradedRelicKey = "UpgradedRelic";
//     private ModelId? _starterRelic;
//     private ModelId? _upgradedRelic;
//     private List<IHoverTip> _extraHoverTips = new List<IHoverTip>();
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     private static Dictionary<ModelId, RelicModel> RefinementUpgrades => new Dictionary<ModelId, RelicModel>
//     {
//         {
//             ModelDb.Relic<BurningBlood>().Id,
//             ModelDb.Relic<BlackBlood>()
//         },
//         {
//             ModelDb.Relic<RingOfTheSnake>().Id,
//             ModelDb.Relic<RingOfTheDrake>()
//         },
//         {
//             ModelDb.Relic<DivineRight>().Id,
//             ModelDb.Relic<DivineDestiny>()
//         },
//         {
//             ModelDb.Relic<BoundPhylactery>().Id,
//             ModelDb.Relic<PhylacteryUnbound>()
//         },
//         {
//             ModelDb.Relic<CrackedCore>().Id,
//             ModelDb.Relic<InfusedCore>()
//         }
//     };
//     [SavedProperty]
//     public ModelId? StarterRelic
//     {
//         get
//         {
//             return _starterRelic;
//         }
//         set
//         {
//             AssertMutable();
//             if (_starterRelic != null)
//             {
//                 throw new InvalidOperationException("Recursive Core setup called twice!");
//             }
//             _starterRelic = value;
//             if (_starterRelic != null)
//             {
//                 RelicModel relicModel = SaveUtil.RelicOrDeprecated(_starterRelic);
//                 _extraHoverTips.AddRange(relicModel.HoverTips);
//                 ((StringVar)DynamicVars["StarterRelic"]).StringValue = relicModel.Title.GetFormattedText();
//             }
//         }
//     }
//     [SavedProperty]
//     public ModelId? UpgradedRelic
//     {
//         get
//         {
//             return _upgradedRelic;
//         }
//         set
//         {
//             AssertMutable();
//             if (_upgradedRelic != null)
//             {
//                 throw new InvalidOperationException("Recursive Core setup called twice!");
//             }
//             _upgradedRelic = value;
//             if (_upgradedRelic != null)
//             {
//                 RelicModel relicModel = SaveUtil.RelicOrDeprecated(_upgradedRelic);
//                 _extraHoverTips.AddRange(relicModel.HoverTips);
//                 ((StringVar)DynamicVars["UpgradedRelic"]).StringValue = relicModel.Title.GetFormattedText();
//             }
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => _extraHoverTips;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("StarterRelic"),
//         new StringVar("UpgradedRelic")
//     });
//     protected override void AfterCloned()
//     {
//         base.AfterCloned();
//         _extraHoverTips = new List<IHoverTip>();
//     }
//     private RelicModel? GetStarterRelic(Player p)
//     {
//         return p.Relics.FirstOrDefault((RelicModel r) => r.Rarity == RelicRarity.Starter);
//     }
//     public RelicModel GetUpgradedStarterRelic(RelicModel starterRelic)
//     {
//         if (RefinementUpgrades.TryGetValue(starterRelic.Id, out RelicModel value))
//         {
//             return value;
//         }
//         return ModelDb.Relic<Circlet>().ToMutable();
//     }
//     public bool SetupForPlayer(Player player)
//     {
//         AssertMutable();
//         RelicModel starterRelic = GetStarterRelic(player);
//         if (starterRelic != null)
//         {
//             StarterRelic = starterRelic.Id;
//             UpgradedRelic = GetUpgradedStarterRelic(starterRelic).Id;
//             return true;
//         }
//         return false;
//     }
//     public void SetupForTests(ModelId starterRelic, ModelId upgradedRelic)
//     {
//         AssertMutable();
//         StarterRelic = starterRelic;
//         UpgradedRelic = upgradedRelic;
//     }
//     public override async Task AfterObtained()
//     {
//         ModelId id = StarterRelic ?? Owner.Relics.First((RelicModel r) => r.Rarity == RelicRarity.Starter).Id;
//         RelicModel relicById = Owner.GetRelicById(id);
//         ModelId id2 = UpgradedRelic ?? GetUpgradedStarterRelic(relicById).Id;
//         RelicModel replace = ModelDb.GetById<RelicModel>(id2).ToMutable();
//         await RelicCmd.Replace(relicById, replace);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TouchOfOrobas;

/// `StarterRelic` (`[SavedProperty]`): `RelicId as i32 + 1`, 0 = null (set by `SetupForPlayer`).
pub const STARTER_RELIC: usize = 0;
/// `UpgradedRelic` (`[SavedProperty]`): `RelicId as i32 + 1`, 0 = null.
pub const UPGRADED_RELIC: usize = 1;

/// `GetUpgradedStarterRelic(starterRelic)` (`RefinementUpgrades`, Circlet otherwise).
pub fn get_upgraded_starter_relic(starter_relic: RelicId) -> RelicId {
    match starter_relic {
        RelicId::BurningBlood => RelicId::BlackBlood,
        RelicId::RingOfTheSnake => RelicId::RingOfTheDrake,
        RelicId::DivineRight => RelicId::DivineDestiny,
        RelicId::BoundPhylactery => RelicId::PhylacteryUnbound,
        RelicId::CrackedCore => RelicId::InfusedCore,
        _ => RelicId::Circlet,
    }
}

fn slot(g: &Game, me: RelicRef, i: usize) -> Option<RelicId> {
    match g.relic(me).unwrap().state[i] {
        0 => None,
        v => Some(RelicId::ALL[(v - 1) as usize]),
    }
}

impl Hooks<RelicRef> for TouchOfOrobas {}

impl RelicBehavior for TouchOfOrobas {
    /// The `StarterRelic` / `UpgradedRelic` StringVars (relic titles), empty until `SetupForPlayer`.
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        let relic = |i: usize| {
            inst.and_then(|r| match r.state[i] {
                0 => None,
                v => RelicId::ALL.get((v - 1) as usize).copied(),
            })
            .map_or(sts2_core::view::TextVar::Empty, sts2_core::view::TextVar::Relic)
        };
        vec![("StarterRelic", relic(STARTER_RELIC)), ("UpgradedRelic", relic(UPGRADED_RELIC))]
    }
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        let id = slot(cx.g, me, STARTER_RELIC)
            .unwrap_or_else(|| cx.player.relics.iter().find(|r| r.id.def().rarity == RelicRarity::Starter).expect("Sequence contains no matching element").id);
        // `Owner.GetRelicById(id)`
        let relic_by_id = cx.get_relic(id).expect("starter relic");
        let id2 = slot(cx.g, me, UPGRADED_RELIC).unwrap_or_else(|| get_upgraded_starter_relic(id));
        RelicCmd::replace(cx, relic_by_id, id2)?;
        Ok(())
    }
}
