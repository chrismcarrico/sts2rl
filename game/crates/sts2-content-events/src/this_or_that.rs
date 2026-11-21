// PORT-STATUS: done
//! `ThisOrThat` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/ThisOrThat.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class ThisOrThat : EventModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new HpLossVar(6m),
//         new GoldVar(0),
//         new StringVar("Curse", ModelDb.Card<Clumsy>().Title)
//     });
//     public override void CalculateVars()
//     {
//         DynamicVars.Gold.BaseValue = Rng.NextInt(41, 69);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Plain, "THIS_OR_THAT.pages.INITIAL.options.PLAIN").ThatDoesDamage(DynamicVars.HpLoss.IntValue),
//             new EventOption(this, Ornate, "THIS_OR_THAT.pages.INITIAL.options.ORNATE", HoverTipFactory.FromCardWithCardHoverTips<Clumsy>())
//         });
//     }
//     private async Task Plain()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.HpLoss.IntValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         await PlayerCmd.GainGold(DynamicVars.Gold.IntValue, Owner);
//         SetEventFinished(L10NLookup("THIS_OR_THAT.pages.PLAIN.description"));
//     }
//     private async Task Ornate()
//     {
//         RelicModel relic = RelicFactory.PullNextRelicFromFront(Owner).ToMutable();
//         await RelicCmd.Obtain(relic, Owner);
//         await CardPileCmd.AddCurseToDeck<Clumsy>(Owner);
//         SetEventFinished(L10NLookup("THIS_OR_THAT.pages.ORNATE.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct ThisOrThat;

impl EventBehavior for ThisOrThat {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "HpLoss", dec!(6));
        event::set_var(cx.g, "Gold", dec!(0));
        event::set_str_var(cx.g, "Curse", CardId::Clumsy.title());
        // CalculateVars
        let gold = event::with_rng(cx, |r| r.next_int_range(41, 69));
        event::set_var(cx.g, "Gold", Dec::from_i32(gold));
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let options = [EventOption::new("THIS_OR_THAT.pages.INITIAL.options.PLAIN"), EventOption::new("THIS_OR_THAT.pages.INITIAL.options.ORNATE")];
        match event::choose_option(cx, PlayerId::SOLO, "THIS_OR_THAT.pages.INITIAL.description", &options)? {
            0 => {
                // Plain
                let loss = event::var_int(cx.g, "HpLoss");
                hp_loss(cx, Dec::from_i32(loss))?;
                let gold = event::var_int(cx.g, "Gold");
                PlayerCmd::gain_gold(cx, PlayerId::SOLO, Dec::from_i32(gold))?;
                event::finish(cx, "THIS_OR_THAT.pages.PLAIN.description")
            }
            _ => {
                // Ornate
                let relic = relic_bag::pull_next_relic_from_front(cx.g, PlayerId::SOLO);
                RelicCmd::obtain(cx, PlayerId::SOLO, relic)?;
                CardPileCmd::add_curse_to_deck(cx, PlayerId::SOLO, CardId::Clumsy)?;
                event::finish(cx, "THIS_OR_THAT.pages.ORNATE.description")
            }
        }
    }
}
