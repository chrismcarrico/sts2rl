// PORT-STATUS: done
//! `DollRoom` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/DollRoom.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class DollRoom : EventModel
// {
//     private struct DollChoice : IComparable<DollChoice>
//     {
//         public RelicModel relic;
//         public string descriptionKey;
//         public int CompareTo(DollChoice other)
//         {
//             return relic.CompareTo(other.relic);
//         }
//     }
//     private const string _takeTimeHpLossKey = "TakeTimeHpLoss";
//     private const string _examineHpLossKey = "ExamineHpLoss";
//     private int? _ambienceHandle;
//     private static readonly DollChoice[] _dolls = new DollChoice[3]
//     {
//         new DollChoice
//         {
//             relic = ModelDb.Relic<DaughterOfTheWind>(),
//             descriptionKey = "DOLL_ROOM.pages.DAUGHTER_OF_WIND.description"
//         },
//         new DollChoice
//         {
//             relic = ModelDb.Relic<MrStruggles>(),
//             descriptionKey = "DOLL_ROOM.pages.MR_STRUGGLES.description"
//         },
//         new DollChoice
//         {
//             relic = ModelDb.Relic<BingBong>(),
//             descriptionKey = "DOLL_ROOM.pages.FABLE.description"
//         }
//     };
//     private int? AmbienceHandle
//     {
//         get
//         {
//             return _ambienceHandle;
//         }
//         set
//         {
//             AssertMutable();
//             _ambienceHandle = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar("TakeTimeHpLoss", 5m, ValueProp.Unblockable | ValueProp.Unpowered),
//         new DamageVar("ExamineHpLoss", 15m, ValueProp.Unblockable | ValueProp.Unpowered)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.CurrentActIndex == 1;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[3]
//         {
//             new EventOption(this, ChooseRandom, "DOLL_ROOM.pages.INITIAL.options.RANDOM"),
//             new EventOption(this, TakeSomeTime, "DOLL_ROOM.pages.INITIAL.options.TAKE_SOME_TIME").ThatDoesDamage(DynamicVars["TakeTimeHpLoss"].BaseValue),
//             new EventOption(this, Examine, "DOLL_ROOM.pages.INITIAL.options.EXAMINE").ThatDoesDamage(DynamicVars["ExamineHpLoss"].BaseValue)
//         });
//     }
//     protected override Task BeforeEventStarted(bool isPreFinished)
//     {
//         if (LocalContext.IsMe(Owner) && TestMode.IsOff)
//         {
//             AmbienceHandle = NDebugAudioManager.Instance.Play("doll_room_amb.mp3");
//         }
//         return Task.CompletedTask;
//     }
//     private async Task ChooseRandom()
//     {
//         await ChooseDollAndShowDescription(Rng.NextItem(_dolls));
//     }
//     private async Task TakeSomeTime()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, (DamageVar)DynamicVars["TakeTimeHpLoss"], null, null);
//         IEnumerable<DollChoice> enumerable = _dolls.ToList().StableShuffle(Rng).Take(2);
//         List<EventOption> list = new List<EventOption>();
//         foreach (DollChoice item in enumerable)
//         {
//             list.Add(OptionFromChoice(item));
//         }
//         SetEventState(L10NLookup("DOLL_ROOM.pages.TAKE_SOME_TIME.description"), list);
//     }
//     private async Task Examine()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, (DamageVar)DynamicVars["ExamineHpLoss"], null, null);
//         IEnumerable<DollChoice> enumerable = _dolls.ToList().StableShuffle(Rng);
//         List<EventOption> list = new List<EventOption>();
//         foreach (DollChoice item in enumerable)
//         {
//             list.Add(OptionFromChoice(item));
//         }
//         SetEventState(L10NLookup("DOLL_ROOM.pages.EXAMINE.description"), list);
//     }
//     private EventOption OptionFromChoice(DollChoice choice)
//     {
//         LocString title = choice.relic.Title;
//         LocString locString = L10NLookup("DOLL_ROOM.pages.TAKE.options.TAKE.description");
//         locString.Add("RelicName", choice.relic.Title);
//         return new EventOption(this, Func, title, locString, choice.relic.Title.GetRawText(), HoverTipFactory.FromRelic(choice.relic)).WithOverridenHistoryName(choice.relic.Title);
//         Task Func()
//         {
//             return ChooseDollAndShowDescription(choice);
//         }
//     }
//     private async Task ChooseDollAndShowDescription(DollChoice choice)
//     {
//         StopAudio();
//         await RelicCmd.Obtain(choice.relic.ToMutable(), Owner);
//         SetEventFinished(L10NLookup(choice.descriptionKey));
//     }
//     protected override void OnEventFinished()
//     {
//         StopAudio();
//     }
//     private void StopAudio()
//     {
//         if (AmbienceHandle.HasValue)
//         {
//             NDebugAudioManager.Instance.Stop(AmbienceHandle.Value);
//             AmbienceHandle = null;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DollRoom;

// DROPPED: `_ambienceHandle`, `BeforeEventStarted`, `OnEventFinished`, `StopAudio`: ambience audio only.

/// `_dolls`: (relic, description key).
const DOLLS: [(RelicId, &str); 3] = [
    (RelicId::DaughterOfTheWind, "DOLL_ROOM.pages.DAUGHTER_OF_WIND.description"),
    (RelicId::MrStruggles, "DOLL_ROOM.pages.MR_STRUGGLES.description"),
    (RelicId::BingBong, "DOLL_ROOM.pages.FABLE.description"),
];

/// `_dolls.ToList().StableShuffle(Rng)`: `List.Sort()` by `DollChoice.CompareTo` (the relic's
/// model id), then `UnstableShuffle`.
fn shuffled_dolls(cx: &mut Cx) -> Vec<(RelicId, &'static str)> {
    let mut list = DOLLS.to_vec();
    sts2_core::dotnet::introsort::sort_by(&mut list, |a, b| a.0.sort_rank().cmp(&b.0.sort_rank()));
    event::with_rng(cx, |r| r.shuffle(&mut list));
    list
}

/// `OptionFromChoice(choice)`: the option is titled after the relic (its text key is the relic's
/// raw title, which has no stable form here; the relic is attached to the option instead).
fn option_from_choice(choice: &(RelicId, &'static str)) -> EventOption {
    // `locString.Add("RelicName", choice.relic.Title)` on the description; the title is the relic's own.
    EventOption::new("DOLL_ROOM.pages.TAKE.options.TAKE").with_relic(choice.0).with_description_var("RelicName", choice.0.title())
}

/// `ChooseDollAndShowDescription(choice)`
fn choose_doll_and_show_description(cx: &mut Cx, choice: (RelicId, &'static str)) -> R {
    let me = event::owner(cx.g);
    RelicCmd::obtain(cx, me, choice.0)?;
    event::finish(cx, choice.1)
}

impl EventBehavior for DollRoom {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "TakeTimeHpLoss", dec!(5));
        event::set_var(cx.g, "ExamineHpLoss", dec!(15));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        g.act_index == 1
    }

    // MP-OK: `LocalContext.IsMe(Owner) && TestMode.IsOff` in BeforeEventStarted only starts the ambience sound.
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options = [
            EventOption::new("DOLL_ROOM.pages.INITIAL.options.RANDOM"),
            EventOption::new("DOLL_ROOM.pages.INITIAL.options.TAKE_SOME_TIME"),
            EventOption::new("DOLL_ROOM.pages.INITIAL.options.EXAMINE"),
        ];
        let (page, list) = match event::choose_option(cx, me, "DOLL_ROOM.pages.INITIAL.description", &options)? {
            0 => {
                // ChooseRandom
                let choice = event::with_rng(cx, |r| r.next_item(&DOLLS)).expect("dolls");
                return choose_doll_and_show_description(cx, choice);
            }
            1 => {
                // TakeSomeTime
                let hp_loss = event::var(cx.g, "TakeTimeHpLoss");
                CreatureCmd::damage_one(cx, me.creature(), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
                let mut list = shuffled_dolls(cx);
                list.truncate(2);
                ("DOLL_ROOM.pages.TAKE_SOME_TIME.description", list)
            }
            _ => {
                // Examine
                let hp_loss = event::var(cx.g, "ExamineHpLoss");
                CreatureCmd::damage_one(cx, me.creature(), hp_loss, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
                ("DOLL_ROOM.pages.EXAMINE.description", shuffled_dolls(cx))
            }
        };
        // The run is over once the damage has killed the player: no further page is shown.
        if cx.is_dead(me.creature()) {
            return Ok(());
        }
        let options: Vec<EventOption> = list.iter().map(option_from_choice).collect();
        let pick = event::choose_option(cx, me, page, &options)?;
        choose_doll_and_show_description(cx, list[pick])
    }
}
