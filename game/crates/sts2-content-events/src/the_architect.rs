// PORT-STATUS: done
//! `TheArchitect` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TheArchitect.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TheArchitect : EventModel
// {
//     private const string _locTable = "ancients";
//     private static readonly LocString _emptyLocString = new LocString("ancients", "PROCEED.description");
//     private static readonly LocString _continueLocString = new LocString("ancients", "THE_ARCHITECT.CONTINUE");
//     private static readonly LocString _respondLocString = new LocString("ancients", "THE_ARCHITECT.RESPOND");
//     private AncientDialogue? _dialogue;
//     private int _currentLineIndex;
//     private NSpeechBubbleVfx? _speechBubble;
//     private Creature? _architectCreature;
//     private int _score;
//     private AncientDialogueSet? _dialogueSet;
//     public override EventLayoutType LayoutType => EventLayoutType.Combat;
//     public override EncounterModel CanonicalEncounter => ModelDb.Encounter<TheArchitectEventEncounter>();
//     public override string LocTable => "ancients";
//     private AncientDialogue? Dialogue
//     {
//         get
//         {
//             return _dialogue;
//         }
//         set
//         {
//             AssertMutable();
//             _dialogue = value;
//         }
//     }
//     private int CurrentLineIndex
//     {
//         get
//         {
//             return _currentLineIndex;
//         }
//         set
//         {
//             AssertMutable();
//             _currentLineIndex = value;
//         }
//     }
//     private NSpeechBubbleVfx? SpeechBubble
//     {
//         get
//         {
//             return _speechBubble;
//         }
//         set
//         {
//             AssertMutable();
//             _speechBubble = value;
//         }
//     }
//     private Creature? ArchitectCreature
//     {
//         get
//         {
//             return _architectCreature;
//         }
//         set
//         {
//             AssertMutable();
//             _architectCreature = value;
//         }
//     }
//     private int Score
//     {
//         get
//         {
//             return _score;
//         }
//         set
//         {
//             AssertMutable();
//             _score = value;
//         }
//     }
//     public override IEnumerable<LocString> GameInfoOptions => Array.Empty<LocString>();
//     private bool IsOnLastLine
//     {
//         get
//         {
//             if (Dialogue != null)
//             {
//                 return CurrentLineIndex >= Dialogue.Lines.Count - 1;
//             }
//             return true;
//         }
//     }
//     public AncientDialogueSet DialogueSet
//     {
//         get
//         {
//             if (_dialogueSet == null)
//             {
//                 _dialogueSet = DefineDialogues();
//                 _dialogueSet.PopulateLocKeys(Id.Entry);
//             }
//             return _dialogueSet;
//         }
//     }
//     protected override void SetInitialEventState(bool isPreFinished)
//     {
//         SetEventState(_emptyLocString, GenerateInitialOptionsWrapper());
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         LoadDialogue();
//         if (Dialogue == null || Dialogue.Lines.Count == 0)
//         {
//             return new _003C_003Ez__ReadOnlySingleElementList<EventOption>(CreateProceedOption());
//         }
//         CurrentLineIndex = 0;
//         return new _003C_003Ez__ReadOnlySingleElementList<EventOption>(CreateOptionForCurrentLine());
//     }
//     public override void OnRoomEnter()
//     {
//         StatsManager.RefreshGlobalStats();
//         ArchitectCreature = NCombatRoom.Instance?.CreatureNodes.FirstOrDefault((NCreature n) => n.Entity.Side == CombatSide.Enemy)?.Entity;
//         Score = ScoreUtility.CalculateScore(Owner.RunState, won: true);
//         if (LocalContext.IsMe(Owner))
//         {
//             if (ArchitectCreature != null)
//             {
//                 GetArchitectAnimationState()?.SetAnimation("_tracks/head_reading", loop: true, 1);
//             }
//             AncientDialogue dialogue = Dialogue;
//             if (dialogue != null)
//             {
//                 IReadOnlyList<AncientDialogueLine> lines = dialogue.Lines;
//                 if (lines != null && lines.Count > 0)
//                 {
//                     ClearCurrentOptions();
//                 }
//             }
//         }
//         TaskHelper.RunSafely(PlayCurrentLine());
//     }
//     public void TriggerVictory()
//     {
//         if (LocalContext.IsMe(Owner))
//         {
//             NCombatRoom.Instance?.SetWaitingForOtherPlayersOverlayVisible(visible: false);
//         }
//     }
//     private static string CharKey<T>() where T : CharacterModel
//     {
//         return ModelDb.Character<T>().Id.Entry;
//     }
//     private static AncientDialogueSet DefineDialogues()
//     {
//         return new AncientDialogueSet
//         {
//             FirstVisitEverDialogue = null,
//             CharacterDialogues = new Dictionary<string, IReadOnlyList<AncientDialogue>>
//             {
//                 [CharKey<Ironclad>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "")
//                     {
//                         VisitIndex = 0,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 1,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 2,
//                         EndAttackers = ArchitectAttackers.Both
//                     }
//                 }),
//                 [CharKey<Silent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[4]
//                 {
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 0,
//                         StartAttackers = ArchitectAttackers.Player,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 1,
//                         StartAttackers = ArchitectAttackers.Player,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 2,
//                         StartAttackers = ArchitectAttackers.Player,
//                         EndAttackers = ArchitectAttackers.Architect
//                     },
//                     new AncientDialogue("")
//                     {
//                         VisitIndex = 3,
//                         StartAttackers = ArchitectAttackers.Player,
//                         EndAttackers = ArchitectAttackers.Architect
//                     }
//                 }),
//                 [CharKey<Defect>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 0,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 1,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 2,
//                         EndAttackers = ArchitectAttackers.Both
//                     }
//                 }),
//                 [CharKey<Necrobinder>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[4]
//                 {
//                     new AncientDialogue("", "")
//                     {
//                         VisitIndex = 0,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "")
//                     {
//                         VisitIndex = 1,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "")
//                     {
//                         VisitIndex = 2,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 3,
//                         EndAttackers = ArchitectAttackers.Both
//                     }
//                 }),
//                 [CharKey<Regent>()] = new _003C_003Ez__ReadOnlyArray<AncientDialogue>(new AncientDialogue[3]
//                 {
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 0,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 1,
//                         EndAttackers = ArchitectAttackers.Both
//                     },
//                     new AncientDialogue("", "", "")
//                     {
//                         VisitIndex = 2,
//                         EndAttackers = ArchitectAttackers.Both
//                     }
//                 })
//             },
//             AgnosticDialogues = Array.Empty<AncientDialogue>()
//         };
//     }
//     private void LoadDialogue()
//     {
//         int charVisits = SaveManager.Instance.Progress.GetStatsForCharacter(Owner.Character.Id)?.TotalWins ?? 0;
//         int wins = SaveManager.Instance.Progress.Wins;
//         List<AncientDialogue> items = DialogueSet.GetValidDialogues(Owner.Character.Id, charVisits, wins, allowAnyCharacterDialogues: false).ToList();
//         Dialogue = Rng.NextItem(items);
//     }
//     private EventOption CreateOptionForCurrentLine()
//     {
//         AncientDialogueLine ancientDialogueLine = Dialogue.Lines[CurrentLineIndex];
//         if (IsOnLastLine)
//         {
//             return CreateProceedOption();
//         }
//         return new EventOption(title: (ancientDialogueLine.NextButtonText != null) ? ancientDialogueLine.NextButtonText : ((ancientDialogueLine.Speaker != AncientDialogueSpeaker.Ancient) ? _continueLocString : _respondLocString), eventModel: this, onChosen: AdvanceDialogue, description: _emptyLocString, textKey: $"{Id.Entry}.dialogue.{CurrentLineIndex}", hoverTips: Array.Empty<IHoverTip>()).ThatWontSaveToChoiceHistory();
//     }
//     private EventOption CreateProceedOption()
//     {
//         return new EventOption(this, WinRun, "PROCEED", false, false).ThatWontSaveToChoiceHistory();
//     }
//     private async Task AdvanceDialogue()
//     {
//         CurrentLineIndex++;
//         IEnumerable<EventOption> eventOptions;
//         if (CurrentLineIndex < Dialogue.Lines.Count)
//         {
//             await PlayCurrentLine();
//             eventOptions = new _003C_003Ez__ReadOnlySingleElementList<EventOption>(CreateOptionForCurrentLine());
//         }
//         else
//         {
//             eventOptions = new _003C_003Ez__ReadOnlySingleElementList<EventOption>(CreateProceedOption());
//         }
//         SetEventState(_emptyLocString, eventOptions);
//     }
//     private async Task WinRun()
//     {
//         if (LocalContext.IsMe(Owner))
//         {
//             await AnimPlayerAttackIfNecessary(Dialogue.EndAttackers);
//             await AnimArchitectAttackIfNecessary(Dialogue.EndAttackers);
//             if (Owner.RunState.Players.Count > 1)
//             {
//                 NCombatRoom.Instance?.SetWaitingForOtherPlayersOverlayVisible(visible: true);
//             }
//             RunManager.Instance.ActChangeSynchronizer.SetLocalPlayerReady();
//         }
//     }
//     private async Task<bool> AnimPlayerAttackIfNecessary(ArchitectAttackers attackers)
//     {
//         if ((attackers != ArchitectAttackers.Player && attackers != ArchitectAttackers.Both) || 1 == 0)
//         {
//             return false;
//         }
//         if (ArchitectCreature == null)
//         {
//             return false;
//         }
//         List<string> shuffledVfx = Owner.Character.GetArchitectAttackVfx();
//         Rng.Shuffle(shuffledVfx);
//         int[] damageParts = DivideWildly(Score, shuffledVfx.Count, Rng);
//         Control vfxContainer = NCombatRoom.Instance?.CombatVfxContainer;
//         for (int i = 0; i < shuffledVfx.Count; i++)
//         {
//             bool isFinalHit = i == shuffledVfx.Count - 1;
//             await CreatureCmd.TriggerAnim(Owner.Creature, "Attack", 0.1f);
//             vfxContainer?.AddChildSafely(NDamageNumVfx.Create(ArchitectCreature, damageParts[i], requireInteractable: false));
//             vfxContainer?.AddChildSafely(NHitSparkVfx.Create(ArchitectCreature, requireInteractable: false));
//             VfxCmd.PlayOnCreatureCenter(ArchitectCreature, shuffledVfx[i]);
//             await CreatureCmd.TriggerAnim(ArchitectCreature, "Hit", 0f);
//             if (isFinalHit)
//             {
//                 NGame.Instance?.ScreenShake(ShakeStrength.Strong, ShakeDuration.Normal);
//             }
//             else
//             {
//                 NGame.Instance?.ScreenShake(ShakeStrength.Weak, ShakeDuration.Short);
//             }
//             if (!isFinalHit)
//             {
//                 await Cmd.Wait(0.1f);
//             }
//         }
//         await Cmd.Wait(2f);
//         return true;
//     }
//     private static int[] DivideWildly(int total, int parts, Rng rng)
//     {
//         if (parts <= 0)
//         {
//             return Array.Empty<int>();
//         }
//         if (parts == 1)
//         {
//             return new int[1] { total };
//         }
//         double[] array = new double[parts];
//         int num = rng.NextInt(parts);
//         int num2;
//         do
//         {
//             num2 = rng.NextInt(parts);
//         }
//         while (num2 == num);
//         for (int i = 0; i < parts; i++)
//         {
//             if (i == num)
//             {
//                 array[i] = rng.NextFloat(2f, 3f);
//             }
//             else if (i == num2)
//             {
//                 array[i] = rng.NextFloat(0.1f, 0.5f);
//             }
//             else
//             {
//                 array[i] = rng.NextFloat(0.7f, 1.3f);
//             }
//         }
//         double num3 = array.Sum();
//         int[] array2 = new int[parts];
//         int num4 = 0;
//         for (int j = 0; j < parts - 1; j++)
//         {
//             array2[j] = Math.Max(1, (int)((double)total * array[j] / num3));
//             num4 += array2[j];
//         }
//         array2[parts - 1] = Math.Max(1, total - num4);
//         return array2;
//     }
//     private async Task AnimArchitectAttackIfNecessary(ArchitectAttackers attackers)
//     {
//         bool flag = (uint)(attackers - 2) <= 1u;
//         if (flag && ArchitectCreature != null)
//         {
//             await CreatureCmd.TriggerAnim(ArchitectCreature, "Attack", 0.5f);
//             VfxCmd.PlayOnCreature(Owner.Creature, "vfx/vfx_attack_lightning");
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NFireBurstVfx.Create(Owner.Creature, 1f));
//             await Cmd.Wait(0.5f);
//         }
//     }
//     private async Task PlayCurrentLine()
//     {
//         if (!LocalContext.IsMe(Owner))
//         {
//             return;
//         }
//         if (SpeechBubble != null)
//         {
//             TaskHelper.RunSafely(SpeechBubble.AnimOut());
//             SpeechBubble = null;
//         }
//         if (Dialogue == null || CurrentLineIndex >= Dialogue.Lines.Count)
//         {
//             return;
//         }
//         AncientDialogueLine line = Dialogue.Lines[CurrentLineIndex];
//         if (line.LineText == null)
//         {
//             return;
//         }
//         Creature speaker = GetSpeaker(line.Speaker);
//         if (speaker == null)
//         {
//             return;
//         }
//         if (CurrentLineIndex == 0)
//         {
//             if (Dialogue.StartAttackers != ArchitectAttackers.None || Dialogue.EndAttackers != ArchitectAttackers.None)
//             {
//                 await Cmd.Wait(0.75f);
//             }
//             bool flag = await AnimPlayerAttackIfNecessary(Dialogue.StartAttackers);
//             if (ArchitectCreature != null)
//             {
//                 if (!flag)
//                 {
//                     await Cmd.Wait(1f);
//                 }
//                 MegaAnimationState state = GetArchitectAnimationState();
//                 state?.SetAnimation("_tracks/head_stop_reading", loop: false, 1);
//                 await Cmd.Wait(0.5f);
//                 state?.SetAnimation("_tracks/head_normal", loop: true, 1);
//             }
//             await AnimArchitectAttackIfNecessary(Dialogue.StartAttackers);
//         }
//         ShowSpeechBubble(line, speaker);
//         if (CurrentLineIndex == 0)
//         {
//             SetEventState(_emptyLocString, new _003C_003Ez__ReadOnlySingleElementList<EventOption>(CreateOptionForCurrentLine()));
//         }
//     }
//     private void ShowSpeechBubble(AncientDialogueLine line, Creature speaker)
//     {
//         SpeechBubble = TalkCmd.Play(line.LineText, speaker, (line.Speaker == AncientDialogueSpeaker.Ancient) ? VfxColor.DarkGray : Owner.Character.SpeechBubbleColor, VfxDuration.Forever);
//     }
//     private Creature? GetSpeaker(AncientDialogueSpeaker speaker)
//     {
//         return speaker switch
//         {
//             AncientDialogueSpeaker.Ancient => ArchitectCreature,
//             AncientDialogueSpeaker.Character => Owner.Creature,
//             _ => null,
//         };
//     }
//     private MegaAnimationState? GetArchitectAnimationState()
//     {
//         return NCombatRoom.Instance?.GetCreatureNode(ArchitectCreature)?.SpineAnimation.GetAnimationState();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TheArchitect;

/// `DefineDialogues().CharacterDialogues[character]`: the number of lines of each dialogue, in
/// order; dialogue `i` has `VisitIndex = i` and none is repeating.
fn character_dialogues(character: CharacterId) -> &'static [usize] {
    match character {
        CharacterId::Ironclad => &[2, 3, 3],
        CharacterId::Silent => &[1, 1, 1, 1],
        CharacterId::Defect => &[3, 3, 3],
        CharacterId::Necrobinder => &[2, 2, 2, 3],
        CharacterId::Regent => &[3, 3, 3],
        #[allow(unreachable_patterns)]
        _ => &[],
    }
}

/// `SaveManager.Instance.Progress.GetStatsForCharacter(Owner.Character.Id)?.TotalWins ?? 0`: the
/// simulator has no profile, so every run is the character's first visit.
const CHAR_VISITS: usize = 0;

/// `LoadDialogue()`: `Dialogue = Rng.NextItem(DialogueSet.GetValidDialogues(character, charVisits, wins, false))`.
/// Returns the chosen dialogue's line count (`None` = `Dialogue == null`).
fn load_dialogue(cx: &mut Cx) -> Option<usize> {
    let me = event::owner(cx.g);
    // GetValidDialogues: no first-visit-ever dialogue; the character's dialogues whose VisitIndex
    // equals charVisits; no dialogue is repeating, so otherwise the list is empty.
    let items: Vec<usize> = character_dialogues(cx.player(me).character).iter().copied().enumerate().filter(|(i, _)| *i == CHAR_VISITS).map(|(_, n)| n).collect();
    event::with_rng(cx, |r| r.next_item(&items))
}

// DROPPED: everything presentational: `OnRoomEnter` (score, animation tracks, `PlayCurrentLine`), speech
// bubbles, `AnimPlayerAttackIfNecessary` / `AnimArchitectAttackIfNecessary` / `DivideWildly` (damage-number
// VFX; they draw from the event's `Rng`, which nothing reads afterwards), `TriggerVictory`.
impl EventBehavior for TheArchitect {
    /// `LayoutType => EventLayoutType.Combat`, `CanonicalEncounter`.
    fn combat_layout_encounter(&self) -> Option<EncounterId> {
        Some(EncounterId::TheArchitectEventEncounter)
    }
    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let dialogue = load_dialogue(cx);
        let lines = dialogue.unwrap_or(0);
        // `CurrentLineIndex`: each line but the last is advanced with a dialogue option
        // (`AdvanceDialogue`, key `"{Id.Entry}.dialogue.{CurrentLineIndex}"`).
        let mut current_line_index = 0;
        // IsOnLastLine: `Dialogue == null || CurrentLineIndex >= Dialogue.Lines.Count - 1`
        while dialogue.is_some() && current_line_index + 1 < lines {
            let options = [EventOption::new(format!("THE_ARCHITECT.dialogue.{current_line_index}"))];
            event::choose_option(cx, me, "PROCEED.description", &options)?;
            current_line_index += 1;
        }
        // CreateProceedOption -> WinRun: `ActChangeSynchronizer.SetLocalPlayerReady()`; with no act left
        // the run is won (`run::enter_next_act` does that once the event has finished).
        // MP-OK: `LocalContext.IsMe(Owner)` in WinRun: the attack animations and the local client's
        // ready signal; the engine's act change waits for every player's event to finish.
        // MP-OK: `if (Owner.RunState.Players.Count > 1) SetWaitingForOtherPlayersOverlayVisible(true)`: UI overlay only.
        // MP-OK: `LocalContext.IsMe(Owner)` in AfterEventStarted: animation and dialogue nodes only (Score is display only).
        // MP-OK: `LocalContext.IsMe(Owner)` in TriggerVictory: hides the waiting overlay only.
        // MP-OK: `!LocalContext.IsMe(Owner)` in PlayCurrentLine: speech bubbles only.
        let options = [EventOption::new("PROCEED")];
        event::choose_option(cx, me, "PROCEED.description", &options)?;
        event::finish(cx, "PROCEED.description")
    }
}
