// PORT-STATUS: done
//! `MadScience` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/MadScience.cs`
//
// Other overrides: PortraitPath, BetaPortraitPath, AllPortraitPaths, Type, TargetType, GainsBlock, OnPlay, OnUpgrade, AddExtraArgsToDescription
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class MadScience : CardModel
// {
//     public const int attackDamage = 12;
//     public const int skillBlock = 8;
//     public const string sappingWeakKey = "SappingWeak";
//     public const int sappingWeakValue = 2;
//     public const string sappingVulnerableKey = "SappingVulnerable";
//     public const int sappingVulnerableValue = 2;
//     public const string violenceHitsKey = "ViolenceHits";
//     public const int violenceHitsValue = 3;
//     public const string chokingDamageKey = "ChokingDamage";
//     public const int chokingDamageValue = 6;
//     public const string energizedEnergyKey = "EnergizedEnergy";
//     public const int energizedEnergyValue = 2;
//     public const string wisdomCardsKey = "WisdomCards";
//     public const int wisdomCardsValue = 3;
//     public const string expertiseStrengthKey = "ExpertiseStrength";
//     public const int expertiseStrengthValue = 2;
//     public const string expertiseDexterityKey = "ExpertiseDexterity";
//     public const int expertiseDexterityValue = 2;
//     public const string curiousReductionKey = "CuriousReduction";
//     public const int curiousReductionValue = 1;
//     private CardType _tinkerTimeType;
//     private TinkerTime.RiderEffect _tinkerTimeRider;
//     private CardModel? _mockedChaosCard;
//     public override string PortraitPath => GetPortraitPath(TinkerTimeType);
//     public override string BetaPortraitPath => CardModel.MissingPortraitPath;
//     public override string[] AllPortraitPaths => new string[3]
//     {
//         GetPortraitPath(CardType.Attack),
//         GetPortraitPath(CardType.Skill),
//         GetPortraitPath(CardType.Power)
//     };
//     public override CardType Type => TinkerTimeType;
//     public override TargetType TargetType
//     {
//         get
//         {
//             if (TinkerTimeType != CardType.Attack)
//             {
//                 return TargetType.Self;
//             }
//             return TargetType.AnyEnemy;
//         }
//     }
//     public override bool GainsBlock => TinkerTimeType == CardType.Skill;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[11]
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
//         new DynamicVar("CuriousReduction", 1m)
//     });
//     [SavedProperty(SerializationCondition.AlwaysSave, -1)]
//     public CardType TinkerTimeType
//     {
//         get
//         {
//             return _tinkerTimeType;
//         }
//         set
//         {
//             AssertMutable();
//             _tinkerTimeType = value;
//         }
//     }
//     [SavedProperty(SerializationCondition.SaveIfNotTypeDefault)]
//     public TinkerTime.RiderEffect TinkerTimeRider
//     {
//         get
//         {
//             return _tinkerTimeRider;
//         }
//         set
//         {
//             AssertMutable();
//             _tinkerTimeRider = value;
//         }
//     }
//     private CardModel? MockedChaosCard
//     {
//         get
//         {
//             return _mockedChaosCard;
//         }
//         set
//         {
//             AssertMutable();
//             _mockedChaosCard = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             if (TinkerTimeRider != TinkerTime.RiderEffect.None)
//             {
//                 return TinkerTime.GetRiderHoverTips(TinkerTimeRider);
//             }
//             return Array.Empty<IHoverTip>();
//         }
//     }
//     public MadScience()
//         : base(1, CardType.Attack, CardRarity.Event, TargetType.AnyEnemy, shouldShowInCardLibrary: false)
//     {
//     }
//     private string GetPortraitPath(CardType cardType)
//     {
//         return ImageHelper.GetImagePath("atlases/card_atlas.sprites/event/" + GetPortraitFilename(cardType) + ".tres");
//     }
//     private string GetPortraitFilename(CardType cardType)
//     {
//         return cardType switch
//         {
//             CardType.Attack => "mad_science_attack",
//             CardType.Skill => "mad_science_skill",
//             CardType.Power => "mad_science_power",
//             CardType.None => "mad_science_attack",
//             _ => throw new InvalidOperationException($"Mad Science is invalid type {TinkerTimeType}."),
//         };
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (TargetType == TargetType.AnyEnemy && cardPlay.Target == null)
//         {
//             ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         }
//         switch (TinkerTimeType)
//         {
//         case CardType.Attack:
//             await ExecuteAttack(choiceContext, cardPlay.Target);
//             break;
//         case CardType.Skill:
//             await ExecuteSkill(cardPlay);
//             break;
//         case CardType.Power:
//             await ExecutePower(choiceContext);
//             break;
//         default:
//             throw new ArgumentOutOfRangeException();
//         }
//         TinkerTime.RiderEffect tinkerTimeRider = TinkerTimeRider;
//         if ((tinkerTimeRider == TinkerTime.RiderEffect.Sapping || (uint)(tinkerTimeRider - 3) <= 3u) ? true : false)
//         {
//             await ExecuteRider(TinkerTimeRider, cardPlay.Target, choiceContext);
//         }
//     }
//     private async Task ExecuteAttack(PlayerChoiceContext choiceContext, Creature target)
//     {
//         int hits = ((TinkerTimeRider != TinkerTime.RiderEffect.Violence) ? 1 : DynamicVars["ViolenceHits"].IntValue);
//         for (int i = 0; i < hits; i++)
//         {
//             await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(target)
//                 .WithHitFx("vfx/vfx_attack_slash")
//                 .Execute(choiceContext);
//         }
//     }
//     private async Task ExecuteSkill(CardPlay cardPlay)
//     {
//         await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, cardPlay);
//     }
//     private async Task ExecutePower(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         switch (TinkerTimeRider)
//         {
//         case TinkerTime.RiderEffect.Expertise:
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars["ExpertiseStrength"].BaseValue, Owner.Creature, this);
//             await PowerCmd.Apply<DexterityPower>(choiceContext, Owner.Creature, DynamicVars["ExpertiseDexterity"].BaseValue, Owner.Creature, this);
//             break;
//         case TinkerTime.RiderEffect.Curious:
//             await PowerCmd.Apply<CuriousPower>(choiceContext, Owner.Creature, DynamicVars["CuriousReduction"].BaseValue, Owner.Creature, this);
//             break;
//         case TinkerTime.RiderEffect.Improvement:
//             await PowerCmd.Apply<ImprovementPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//             break;
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
//     protected override void AddExtraArgsToDescription(LocString description)
//     {
//         description.Add("CardType", TinkerTimeType.ToString());
//         description.Add("HasRider", TinkerTimeRider != TinkerTime.RiderEffect.None);
//         TinkerTime.RiderEffect[] values = Enum.GetValues<TinkerTime.RiderEffect>();
//         for (int i = 0; i < values.Length; i++)
//         {
//             TinkerTime.RiderEffect riderEffect = values[i];
//             description.Add(riderEffect.ToString(), TinkerTimeRider == riderEffect);
//         }
//     }
//     private async Task ExecuteRider(TinkerTime.RiderEffect rider, Creature? target, PlayerChoiceContext choiceContext)
//     {
//         switch (rider)
//         {
//         case TinkerTime.RiderEffect.Sapping:
//             await PowerCmd.Apply<WeakPower>(choiceContext, target, DynamicVars["SappingWeak"].BaseValue, Owner.Creature, this);
//             await PowerCmd.Apply<VulnerablePower>(choiceContext, target, DynamicVars["SappingVulnerable"].BaseValue, Owner.Creature, this);
//             break;
//         case TinkerTime.RiderEffect.Choking:
//             await PowerCmd.Apply<StranglePower>(choiceContext, target, DynamicVars["ChokingDamage"].BaseValue, Owner.Creature, this);
//             break;
//         case TinkerTime.RiderEffect.Energized:
//             await PlayerCmd.GainEnergy(DynamicVars["EnergizedEnergy"].IntValue, Owner);
//             break;
//         case TinkerTime.RiderEffect.Wisdom:
//             await CardPileCmd.Draw(choiceContext, DynamicVars["WisdomCards"].IntValue, Owner);
//             break;
//         case TinkerTime.RiderEffect.Chaos:
//         {
//             CardModel cardModel = ((MockedChaosCard == null) ? CardFactory.GetDistinctForCombat(Owner, Owner.Character.CardPool.GetUnlockedCards(Owner.UnlockState, Owner.RunState.CardMultiplayerConstraint), 1, Owner.RunState.Rng.CombatCardGeneration).First() : MockedChaosCard);
//             cardModel.SetToFreeThisTurn();
//             await CardPileCmd.Add(cardModel, PileType.Hand);
//             break;
//         }
//         default:
//             throw new ArgumentOutOfRangeException("rider", rider, null);
//         }
//     }
//     public void MockChaosCard(CardModel card)
//     {
//         AssertMutable();
//         card.AssertMutable();
//         MockedChaosCard = card;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct MadScience;

use sts2_core::shared::mad_science::RiderEffect;
pub use sts2_core::shared::mad_science::{TINKER_TIME_RIDER, TINKER_TIME_TYPE};

pub const TYPE_ATTACK: i32 = CardType::Attack as i32;
pub const TYPE_SKILL: i32 = CardType::Skill as i32;
pub const TYPE_POWER: i32 = CardType::Power as i32;

/// `TinkerTime.RiderEffect`
pub const RIDER_NONE: i32 = RiderEffect::None as i32;
pub const RIDER_SAPPING: i32 = RiderEffect::Sapping as i32;
pub const RIDER_VIOLENCE: i32 = RiderEffect::Violence as i32;
pub const RIDER_CHOKING: i32 = RiderEffect::Choking as i32;
pub const RIDER_ENERGIZED: i32 = RiderEffect::Energized as i32;
pub const RIDER_WISDOM: i32 = RiderEffect::Wisdom as i32;
pub const RIDER_CHAOS: i32 = RiderEffect::Chaos as i32;
pub const RIDER_EXPERTISE: i32 = RiderEffect::Expertise as i32;
pub const RIDER_CURIOUS: i32 = RiderEffect::Curious as i32;
pub const RIDER_IMPROVEMENT: i32 = RiderEffect::Improvement as i32;

impl Hooks<CardUid> for MadScience {}

// DROPPED: `_mockedChaosCard` / `MockChaosCard` (test injection only), portrait paths,
// `AddExtraArgsToDescription`.
impl CardBehavior for MadScience {
    /// `AddExtraArgsToDescription`: `HasRider` and one flag per `TinkerTime.RiderEffect`.
    fn text_vars(&self, g: &Game, me: CardUid) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        const RIDERS: [(&str, i32); 9] = [
            ("Sapping", RIDER_SAPPING),
            ("Violence", RIDER_VIOLENCE),
            ("Choking", RIDER_CHOKING),
            ("Energized", RIDER_ENERGIZED),
            ("Wisdom", RIDER_WISDOM),
            ("Chaos", RIDER_CHAOS),
            ("Expertise", RIDER_EXPERTISE),
            ("Curious", RIDER_CURIOUS),
            ("Improvement", RIDER_IMPROVEMENT),
        ];
        let rider = g.card(me).state[TINKER_TIME_RIDER];
        let mut out = vec![("HasRider", sts2_core::view::TextVar::Flag(rider != RIDER_NONE))];
        out.extend(RIDERS.iter().map(|(name, r)| (*name, sts2_core::view::TextVar::Flag(rider == *r))));
        out
    }
    /// `Type => TinkerTimeType`
    fn card_type(&self, card: &CardInst) -> CardType {
        match card.state[TINKER_TIME_TYPE] {
            TYPE_ATTACK => CardType::Attack,
            TYPE_SKILL => CardType::Skill,
            TYPE_POWER => CardType::Power,
            _ => CardType::None,
        }
    }
    fn target_type(&self, g: &Game, me: CardUid) -> TargetType {
        if g.card(me).state[TINKER_TIME_TYPE] != TYPE_ATTACK {
            return TargetType::Self_;
        }
        TargetType::AnyEnemy
    }
    fn gains_block(&self, g: &Game, me: CardUid) -> bool {
        g.card(me).state[TINKER_TIME_TYPE] == TYPE_SKILL
    }
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        if card::target_type(cx.g, me) == TargetType::AnyEnemy && play.target.is_none() {
            panic!("cardPlay.Target");
        }
        let ty = cx.card(me).state[TINKER_TIME_TYPE];
        let rider = cx.card(me).state[TINKER_TIME_RIDER];
        if ty == TYPE_ATTACK {
            execute_attack(cx, me, play.target.expect("cardPlay.Target"), rider)?;
        } else if ty == TYPE_SKILL {
            // ExecuteSkill
            let p = cx.owner_creature(me);
            CreatureCmd::gain_block_var(cx, p, me, Var::Block, Some(play))?;
        } else if ty == TYPE_POWER {
            execute_power(cx, me, rider)?;
        } else {
            panic!("ArgumentOutOfRangeException: Mad Science has no TinkerTimeType");
        }
        // `rider == Sapping || (uint)(rider - 3) <= 3u`: Sapping, Choking, Energized, Wisdom, Chaos.
        if rider == RIDER_SAPPING || (RIDER_CHOKING..=RIDER_CHAOS).contains(&rider) {
            execute_rider(cx, me, rider, play.target)?;
        }
        Ok(())
    }
}

/// `ExecuteAttack(choiceContext, target)`
fn execute_attack(cx: &mut Cx, me: CardUid, target: CreatureId, rider: i32) -> R {
    let hits = if rider != RIDER_VIOLENCE { 1 } else { cx.card(me).var_int(Var::ViolenceHits) };
    for _ in 0..hits {
        DamageCmd::attack(cx.card(me).var(Var::Damage)).from_card(me).targeting(cx.g, target).execute(cx)?;
    }
    Ok(())
}

/// `ExecutePower(choiceContext)`
fn execute_power(cx: &mut Cx, me: CardUid, rider: i32) -> R {
    use sts2_core::cmd::power::apply_self;
    if rider == RIDER_EXPERTISE {
        let (s, d) = (cx.card(me).var(Var::ExpertiseStrength), cx.card(me).var(Var::ExpertiseDexterity));
        apply_self(cx, me, PowerId::StrengthPower, s)?;
        apply_self(cx, me, PowerId::DexterityPower, d)?;
    } else if rider == RIDER_CURIOUS {
        let a = cx.card(me).var(Var::CuriousReduction);
        apply_self(cx, me, PowerId::CuriousPower, a)?;
    } else if rider == RIDER_IMPROVEMENT {
        apply_self(cx, me, PowerId::ImprovementPower, Dec::ONE)?;
    }
    Ok(())
}

/// `ExecuteRider(rider, target, choiceContext)`
fn execute_rider(cx: &mut Cx, me: CardUid, rider: i32, target: Option<CreatureId>) -> R {
    let owner = cx.owner_creature(me);
    match rider {
        RIDER_SAPPING => {
            let target = target.expect("target");
            let (w, v) = (cx.card(me).var(Var::SappingWeak), cx.card(me).var(Var::SappingVulnerable));
            PowerCmd::apply(cx, PowerId::WeakPower, target, w, Some(owner), Some(me))?;
            PowerCmd::apply(cx, PowerId::VulnerablePower, target, v, Some(owner), Some(me))?;
        }
        RIDER_CHOKING => {
            let target = target.expect("target");
            let a = cx.card(me).var(Var::ChokingDamage);
            PowerCmd::apply(cx, PowerId::StranglePower, target, a, Some(owner), Some(me))?;
        }
        RIDER_ENERGIZED => {
            let a = Dec::from_i32(cx.card(me).var_int(Var::EnergizedEnergy));
            PlayerCmd::gain_energy(cx, cx.owner(me), a)?;
        }
        RIDER_WISDOM => {
            let a = Dec::from_i32(cx.card(me).var_int(Var::WisdomCards));
            CardPileCmd::draw(cx, cx.owner(me), a, false)?;
        }
        RIDER_CHAOS => {
            let pool = CardFactory::character_cards(cx.g, cx.owner(me));
            let card_model =
                CardFactory::get_distinct_for_combat(cx.g, cx.owner(me), &pool, 1, Stream::CombatCardGeneration).first().copied().expect("Sequence contains no elements");
            cx.card_mut(card_model).set_to_free_this_turn();
            // `CardPileCmd.Add`, not `AddGeneratedCardToCombat`, as in C#.
            CardPileCmd::add_to(cx, card_model, PileType::Hand)?;
        }
        _ => panic!("ArgumentOutOfRangeException: rider"),
    }
    Ok(())
}
