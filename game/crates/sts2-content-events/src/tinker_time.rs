// PORT-STATUS: done
//! `TinkerTime` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TinkerTime.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TinkerTime : EventModel
// {
//     public enum RiderEffect
//     {
//         None,
//         Sapping,
//         Violence,
//         Choking,
//         Energized,
//         Wisdom,
//         Chaos,
//         Expertise,
//         Curious,
//         Improvement
//     }
//     private CardType _chosenCardType;
//     private CardType ChosenCardType
//     {
//         get
//         {
//             return _chosenCardType;
//         }
//         set
//         {
//             AssertMutable();
//             _chosenCardType = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[12]
//     {
//         new DamageVar(12m, ValueProp.Move),
//         new BlockVar(8m, ValueProp.Move),
//         new PowerVar<WeakPower>("SappingWeak", 2m),
//         new PowerVar<VulnerablePower>("SappingVulnerable", 2m),
//         new DynamicVar("ViolenceHits", 3m),
//         new PowerVar<StranglePower>("ChokingDamage", 6m),
//         new EnergyVar("EnergizedEnergy", 2),
//         new CardsVar("WisdomCards", 3),
//         new PowerVar<StrengthPower>("ExpertiseStrength", 2m),
//         new PowerVar<DexterityPower>("ExpertiseDexterity", 2m),
//         new DynamicVar("CuriousReduction", 1m),
//         new EnergyVar("energyPrefix", 1)
//     });
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlySingleElementList<EventOption>(new EventOption(this, ChooseCardType, "TINKER_TIME.pages.INITIAL.options.CHOOSE_CARD_TYPE"));
//     }
//     private Task ChooseCardType()
//     {
//         IEnumerable<EventOption> collection = new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//         {
//             new EventOption(this, Attack, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.ATTACK", GetCardTypeHoverTip(CardType.Attack)),
//             new EventOption(this, Skill, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.SKILL", GetCardTypeHoverTip(CardType.Skill)),
//             new EventOption(this, Power, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.POWER", GetCardTypeHoverTip(CardType.Power))
//         });
//         SetEventState(L10NLookup("TINKER_TIME.pages.CHOOSE_CARD_TYPE.description"), collection.TakeRandom(2, Rng));
//         return Task.CompletedTask;
//     }
//     private CardHoverTip GetCardTypeHoverTip(CardType cardType)
//     {
//         MadScience madScience = Owner.RunState.CreateCard<MadScience>(Owner);
//         madScience.TinkerTimeType = cardType;
//         madScience.TinkerTimeRider = RiderEffect.None;
//         return new CardHoverTip(madScience);
//     }
//     private Task Attack()
//     {
//         ChosenCardType = CardType.Attack;
//         return ChooseRiderEffect();
//     }
//     private Task Skill()
//     {
//         ChosenCardType = CardType.Skill;
//         return ChooseRiderEffect();
//     }
//     private Task Power()
//     {
//         ChosenCardType = CardType.Power;
//         return ChooseRiderEffect();
//     }
//     private Task ChooseRiderEffect()
//     {
//         List<RiderEffect> riders = (ChosenCardType switch
//         {
//             CardType.Attack => (IEnumerable<RiderEffect>)new _003C_003Ez__ReadOnlyArray<RiderEffect>(new RiderEffect[3]
//             {
//                 RiderEffect.Sapping,
//                 RiderEffect.Violence,
//                 RiderEffect.Choking
//             }),
//             CardType.Skill => new _003C_003Ez__ReadOnlyArray<RiderEffect>(new RiderEffect[3]
//             {
//                 RiderEffect.Energized,
//                 RiderEffect.Wisdom,
//                 RiderEffect.Chaos
//             }),
//             CardType.Power => new _003C_003Ez__ReadOnlyArray<RiderEffect>(new RiderEffect[3]
//             {
//                 RiderEffect.Expertise,
//                 RiderEffect.Curious,
//                 RiderEffect.Improvement
//             }),
//             _ => throw new ArgumentOutOfRangeException(),
//         }).TakeRandom(2, Rng).ToList();
//         SetEventState(L10NLookup("TINKER_TIME.pages.CHOOSE_RIDER.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, () => RiderChosen(riders[0]), GetRiderLocKey(riders[0]), GetRiderHoverTip(riders[0])),
//             new EventOption(this, () => RiderChosen(riders[1]), GetRiderLocKey(riders[1]), GetRiderHoverTip(riders[1]))
//         }));
//         return Task.CompletedTask;
//     }
//     private CardHoverTip GetRiderHoverTip(RiderEffect rider)
//     {
//         MadScience madScience = Owner.RunState.CreateCard<MadScience>(Owner);
//         madScience.TinkerTimeType = ChosenCardType;
//         madScience.TinkerTimeRider = rider;
//         return new CardHoverTip(madScience);
//     }
//     private async Task RiderChosen(RiderEffect rider)
//     {
//         MadScience madScience = Owner.RunState.CreateCard<MadScience>(Owner);
//         madScience.TinkerTimeType = ChosenCardType;
//         madScience.TinkerTimeRider = rider;
//         CardCmd.PreviewCardPileAdd(await CardPileCmd.Add(madScience, PileType.Deck), 3f);
//         SetEventFinished(L10NLookup("TINKER_TIME.pages.DONE.description"));
//     }
//     private static string GetRiderLocKey(RiderEffect rider)
//     {
//         return rider switch
//         {
//             RiderEffect.None => throw new ArgumentOutOfRangeException("rider", rider, "None is not a valid rider"),
//             RiderEffect.Sapping => "TINKER_TIME.pages.CHOOSE_RIDER.options.SAPPING",
//             RiderEffect.Violence => "TINKER_TIME.pages.CHOOSE_RIDER.options.VIOLENCE",
//             RiderEffect.Choking => "TINKER_TIME.pages.CHOOSE_RIDER.options.CHOKING",
//             RiderEffect.Energized => "TINKER_TIME.pages.CHOOSE_RIDER.options.ENERGIZED",
//             RiderEffect.Wisdom => "TINKER_TIME.pages.CHOOSE_RIDER.options.WISDOM",
//             RiderEffect.Chaos => "TINKER_TIME.pages.CHOOSE_RIDER.options.CHAOS",
//             RiderEffect.Expertise => "TINKER_TIME.pages.CHOOSE_RIDER.options.EXPERTISE",
//             RiderEffect.Curious => "TINKER_TIME.pages.CHOOSE_RIDER.options.CURIOUS",
//             RiderEffect.Improvement => "TINKER_TIME.pages.CHOOSE_RIDER.options.IMPROVEMENT",
//             _ => throw new ArgumentOutOfRangeException("rider", rider, null),
//         };
//     }
//     public static IHoverTip[] GetRiderHoverTips(RiderEffect rider)
//     {
//         return rider switch
//         {
//             RiderEffect.None => Array.Empty<IHoverTip>(),
//             RiderEffect.Sapping => new IHoverTip[2]
//             {
//                 HoverTipFactory.FromPower<WeakPower>(),
//                 HoverTipFactory.FromPower<VulnerablePower>()
//             },
//             RiderEffect.Violence => Array.Empty<IHoverTip>(),
//             RiderEffect.Choking => new IHoverTip[1] { HoverTipFactory.FromPower<StranglePower>() },
//             RiderEffect.Energized => Array.Empty<IHoverTip>(),
//             RiderEffect.Wisdom => Array.Empty<IHoverTip>(),
//             RiderEffect.Chaos => Array.Empty<IHoverTip>(),
//             RiderEffect.Expertise => new IHoverTip[2]
//             {
//                 HoverTipFactory.FromPower<StrengthPower>(),
//                 HoverTipFactory.FromPower<DexterityPower>()
//             },
//             RiderEffect.Curious => Array.Empty<IHoverTip>(),
//             RiderEffect.Improvement => Array.Empty<IHoverTip>(),
//             _ => throw new ArgumentOutOfRangeException("rider", rider, null),
//         };
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TinkerTime;

// Slots of `MadScience` (`crates/sts2-content-cards-shared/src/mad_science.rs`), repeated here because
// the events crate cannot import the cards crate: `TINKER_TIME_TYPE`, `TINKER_TIME_RIDER`.
/// `MadScience.TinkerTimeType`: a `CardType` discriminant.
const TINKER_TIME_TYPE: usize = 0;
/// `MadScience.TinkerTimeRider`: a `TinkerTime.RiderEffect` discriminant.
const TINKER_TIME_RIDER: usize = 1;

/// `TinkerTime.RiderEffect` (same discriminants as `mad_science::RIDER_*`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RiderEffect {
    None = 0,
    Sapping = 1,
    Violence = 2,
    Choking = 3,
    Energized = 4,
    Wisdom = 5,
    Chaos = 6,
    Expertise = 7,
    Curious = 8,
    Improvement = 9,
}

/// `GetRiderLocKey(rider)`
fn rider_loc_key(rider: RiderEffect) -> &'static str {
    match rider {
        RiderEffect::None => panic!("None is not a valid rider"),
        RiderEffect::Sapping => "TINKER_TIME.pages.CHOOSE_RIDER.options.SAPPING",
        RiderEffect::Violence => "TINKER_TIME.pages.CHOOSE_RIDER.options.VIOLENCE",
        RiderEffect::Choking => "TINKER_TIME.pages.CHOOSE_RIDER.options.CHOKING",
        RiderEffect::Energized => "TINKER_TIME.pages.CHOOSE_RIDER.options.ENERGIZED",
        RiderEffect::Wisdom => "TINKER_TIME.pages.CHOOSE_RIDER.options.WISDOM",
        RiderEffect::Chaos => "TINKER_TIME.pages.CHOOSE_RIDER.options.CHAOS",
        RiderEffect::Expertise => "TINKER_TIME.pages.CHOOSE_RIDER.options.EXPERTISE",
        RiderEffect::Curious => "TINKER_TIME.pages.CHOOSE_RIDER.options.CURIOUS",
        RiderEffect::Improvement => "TINKER_TIME.pages.CHOOSE_RIDER.options.IMPROVEMENT",
    }
}

// DROPPED: GetCardTypeHoverTip, GetRiderHoverTip, GetRiderHoverTips: hover tips (the preview cards they
// create are never added to a pile and draw no RNG).
impl EventBehavior for TinkerTime {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "Damage", dec!(12));
        event::set_var(cx.g, "Block", dec!(8));
        event::set_var(cx.g, "SappingWeak", dec!(2));
        event::set_var(cx.g, "SappingVulnerable", dec!(2));
        event::set_var(cx.g, "ViolenceHits", dec!(3));
        event::set_var(cx.g, "ChokingDamage", dec!(6));
        event::set_var(cx.g, "EnergizedEnergy", dec!(2));
        event::set_var(cx.g, "WisdomCards", dec!(3));
        event::set_var(cx.g, "ExpertiseStrength", dec!(2));
        event::set_var(cx.g, "ExpertiseDexterity", dec!(2));
        event::set_var(cx.g, "CuriousReduction", dec!(1));
        event::set_var(cx.g, "energyPrefix", dec!(1));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [EventOption::new("TINKER_TIME.pages.INITIAL.options.CHOOSE_CARD_TYPE")];
        event::choose_option(cx, "TINKER_TIME.pages.INITIAL.description", &options)?;

        // ChooseCardType: `collection.TakeRandom(2, Rng)` = `ToList().UnstableShuffle(rng).Take(2)`.
        let mut types = [
            (CardType::Attack, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.ATTACK"),
            (CardType::Skill, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.SKILL"),
            (CardType::Power, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.options.POWER"),
        ];
        event::with_rng(cx, |r| r.shuffle(&mut types));
        let options: Vec<EventOption> = types.iter().take(2).map(|(_, key)| EventOption::new(*key)).collect();
        let pick = event::choose_option(cx, "TINKER_TIME.pages.CHOOSE_CARD_TYPE.description", &options)?;
        // Attack / Skill / Power: `ChosenCardType = ..`
        let chosen_card_type = types[pick].0;

        // ChooseRiderEffect
        let mut riders = match chosen_card_type {
            CardType::Attack => [RiderEffect::Sapping, RiderEffect::Violence, RiderEffect::Choking],
            CardType::Skill => [RiderEffect::Energized, RiderEffect::Wisdom, RiderEffect::Chaos],
            CardType::Power => [RiderEffect::Expertise, RiderEffect::Curious, RiderEffect::Improvement],
            _ => panic!("ArgumentOutOfRangeException"),
        };
        event::with_rng(cx, |r| r.shuffle(&mut riders));
        let options = [EventOption::new(rider_loc_key(riders[0])), EventOption::new(rider_loc_key(riders[1]))];
        let pick = event::choose_option(cx, "TINKER_TIME.pages.CHOOSE_RIDER.description", &options)?;

        // RiderChosen(riders[pick])
        let mad_science = run::create_card(cx.g, CardId::MadScience);
        cx.card_mut(mad_science).state[TINKER_TIME_TYPE] = chosen_card_type as i32;
        cx.card_mut(mad_science).state[TINKER_TIME_RIDER] = riders[pick] as i32;
        CardPileCmd::add_to(cx, mad_science, PileType::Deck)?;
        event::finish(cx, "TINKER_TIME.pages.DONE.description")
    }
}
