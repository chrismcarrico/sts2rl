// PORT-STATUS: done
//! `CrystalSphere` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/CrystalSphere.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class CrystalSphere : EventModel
// {
//     private const string _uncoverFutureCostKey = "UncoverFutureCost";
//     private const string _uncoverFutureProphesizeKey = "UncoverFutureProphesizeCount";
//     private const string _paymentPlanKey = "PaymentPlanCount";
//     private const int _uncoverFutureCost = 50;
//     private const int _uncoverFutureRandomMin = 1;
//     private const int _uncoverFutureRandomMax = 50;
//     private const int _uncoverFutureProphesizeCount = 3;
//     private const int _paymentPlanCount = 6;
//     public override bool IsDeterministic => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[4]
//     {
//         new DynamicVar("UncoverFutureCost", 50m),
//         new DynamicVar("UncoverFutureProphesizeCount", 3m),
//         new DynamicVar("PaymentPlanCount", 6m),
//         new StringVar("CurseTitle", ModelDb.Card<Debt>().Title)
//     });
//     public override void CalculateVars()
//     {
//         DynamicVars["UncoverFutureCost"].BaseValue += (decimal)Rng.NextInt(1, 50);
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.Players.All((Player p) => p.Gold >= 100))
//         {
//             return runState.CurrentActIndex > 0;
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, UncoverFuture, "CRYSTAL_SPHERE.pages.INITIAL.options.UNCOVER_FUTURE"),
//             new EventOption(this, PaymentPlan, "CRYSTAL_SPHERE.pages.INITIAL.options.PAYMENT_PLAN", HoverTipFactory.FromCardWithCardHoverTips<Debt>())
//         });
//     }
//     private async Task UncoverFuture()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["UncoverFutureCost"].BaseValue, Owner, GoldLossType.Spent);
//         CrystalSphereMinigame crystalSphereMinigame = new CrystalSphereMinigame(Owner, Rng, 3);
//         await crystalSphereMinigame.PlayMinigame();
//         SetEventFinished(L10NLookup("CRYSTAL_SPHERE.pages.FINISH.description"));
//     }
//     private async Task PaymentPlan()
//     {
//         await CardPileCmd.AddCurseToDeck<Debt>(Owner);
//         CrystalSphereMinigame crystalSphereMinigame = new CrystalSphereMinigame(Owner, Rng, 6);
//         await crystalSphereMinigame.PlayMinigame();
//         SetEventFinished(L10NLookup("CRYSTAL_SPHERE.pages.FINISH.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrystalSphere;

/// `CrystalSphereMinigame` and its items/cells (`MegaCrit.Sts2.Core.Events.Custom.CrystalSphereEvent`).
///
/// The minigame is plain local data inside the event's `run`: every answered choice replays `run`
/// from the start, which rebuilds the grid with the same RNG draws.
pub mod minigame {
    use sts2_core::exec::{Board, BoardCell, BoardItem, BoardTool};
    use sts2_core::prelude::*;

    /// `_defaultWidth` / `_defaultHeight`
    pub const SIZE: i32 = 11;
    const N: usize = SIZE as usize;

    /// `CrystalSphereMinigame.CrystalSphereToolType`
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Tool {
        None,
        Small,
        Big,
    }

    /// The `CrystalSphereItem` subclasses with their constructor arguments.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum ItemKind {
        /// `CrystalSphereRelic`
        Relic,
        /// `CrystalSpherePotion(rarity)`
        Potion(PotionRarity),
        /// `CrystalSphereCardReward(rarity, owner)`
        CardReward(CardRarity),
        /// `CrystalSphereCurse`
        Curse,
        /// `CrystalSphereGold(isBig)`
        Gold { is_big: bool },
    }

    impl ItemKind {
        /// `Size` (X, Y)
        pub fn size(self) -> (i32, i32) {
            match self {
                ItemKind::Relic => (4, 4),
                ItemKind::Potion(PotionRarity::Rare) => (2, 2),
                ItemKind::Potion(_) => (1, 3),
                ItemKind::CardReward(_) => (2, 2),
                ItemKind::Curse => (2, 2),
                ItemKind::Gold { is_big: false } => (1, 1),
                ItemKind::Gold { is_big: true } => (2, 1),
            }
        }
        /// `IsGood`
        pub fn is_good(self) -> bool {
            self != ItemKind::Curse
        }
        /// The kind as a cell of the request's board shows it.
        pub fn board_item(self) -> BoardItem {
            match self {
                ItemKind::Relic => BoardItem::Relic,
                ItemKind::Potion(PotionRarity::Rare) => BoardItem::RarePotion,
                ItemKind::Potion(_) => BoardItem::Potion,
                ItemKind::CardReward(CardRarity::Rare) => BoardItem::RareCardReward,
                ItemKind::CardReward(CardRarity::Uncommon) => BoardItem::UncommonCardReward,
                ItemKind::CardReward(_) => BoardItem::CommonCardReward,
                ItemKind::Curse => BoardItem::Curse,
                ItemKind::Gold { is_big: false } => BoardItem::Gold,
                ItemKind::Gold { is_big: true } => BoardItem::BigGold,
            }
        }
        /// One character per kind for the textual view of the grid (see [`Minigame::view`]).
        pub fn symbol(self) -> char {
            match self {
                ItemKind::Relic => 'R',
                ItemKind::Potion(PotionRarity::Rare) => 'O',
                ItemKind::Potion(_) => 'o',
                ItemKind::CardReward(CardRarity::Rare) => '3',
                ItemKind::CardReward(CardRarity::Uncommon) => '2',
                ItemKind::CardReward(_) => '1',
                ItemKind::Curse => 'X',
                ItemKind::Gold { is_big: false } => 'g',
                ItemKind::Gold { is_big: true } => 'G',
            }
        }
    }

    /// A `CrystalSphereItem` instance.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Item {
        pub kind: ItemKind,
        /// `Position` (stays (0, 0) for an item that was never placed).
        pub position: (i32, i32),
        /// How many times `OnItemRevealed` is subscribed to `Revealed`: `PopulateItems` subscribes
        /// every item in `_items` on each attempt, so items of a failed attempt are subscribed again.
        pub subscriptions: u32,
    }

    /// `CrystalSphereMinigame`
    #[derive(Clone, PartialEq, Eq, Debug)]
    pub struct Minigame {
        /// `cells[x, y].IsHidden`
        pub hidden: [[bool; N]; N],
        /// `cells[x, y].Item` as an index into `items`.
        pub cell_item: [[Option<usize>; N]; N],
        /// `_items`
        pub items: Vec<Item>,
        /// `_revealed` (indices into `items`, in reveal order, once per subscription).
        pub revealed: Vec<usize>,
        /// `DivinationCount`
        pub divination_count: i32,
        /// `PlacedAllItems`
        pub placed_all_items: bool,
        /// `CrystalSphereTool`
        pub tool: Tool,
    }

    /// `GetHorizontalCells(x, y)`
    pub fn horizontal_cells(x: i32, y: i32) -> Vec<(i32, i32)> {
        let mut list = Vec::new();
        for i in [-1, 1] {
            let num = x + i;
            if num >= 0 && num < 11 {
                list.push((num, y));
            }
        }
        list
    }

    /// `GetVerticalCells(x, y)`
    pub fn vertical_cells(x: i32, y: i32) -> Vec<(i32, i32)> {
        let mut list = Vec::new();
        for i in [-1, 1] {
            let num = y + i;
            if num >= 0 && num < 11 {
                list.push((x, num));
            }
        }
        list
    }

    /// `GetDiagonalCells(x, y)`
    pub fn diagonal_cells(x: i32, y: i32) -> Vec<(i32, i32)> {
        let mut list = Vec::new();
        for i in [-1, 1] {
            for j in [-1, 1] {
                let num = x + i;
                let num2 = y + j;
                if num >= 0 && num < 11 && num2 >= 0 && num2 < 11 {
                    list.push((num, num2));
                }
            }
        }
        list
    }

    /// `GetAdjacentCells(x, y)`: horizontal, vertical, diagonal, then the cell itself.
    pub fn adjacent_cells(x: i32, y: i32) -> Vec<(i32, i32)> {
        let mut list = horizontal_cells(x, y);
        list.extend(vertical_cells(x, y));
        list.extend(diagonal_cells(x, y));
        list.push((x, y));
        list
    }

    impl Minigame {
        /// `new CrystalSphereMinigame(owner, rng, divinationCount)` with the event's `Rng`.
        pub fn new(cx: &mut Cx, divination_count: i32) -> R<Minigame> {
            let mut game = Minigame {
                hidden: [[true; N]; N],
                cell_item: [[None; N]; N],
                items: Vec::new(),
                revealed: Vec::new(),
                divination_count: 0,
                placed_all_items: false,
                tool: Tool::None,
            };
            let mut list2: Vec<(i32, i32)> = vec![(0, 0), (SIZE - 1, 0), (SIZE - 1, SIZE - 1), (0, SIZE - 1)];
            for _ in 0..2 {
                let mut list3 = list2.clone();
                for c in &list2 {
                    list3.extend(horizontal_cells(c.0, c.1));
                }
                for c in &list2 {
                    list3.extend(vertical_cells(c.0, c.1));
                }
                list2 = list3;
            }
            for item in list2 {
                game.clear_cell(cx, item.0, item.1)?;
            }
            let mut num3 = 0;
            loop {
                game.placed_all_items = game.populate_items(cx);
                num3 += 1;
                if game.placed_all_items || num3 >= 10 {
                    break;
                }
            }
            game.divination_count = divination_count;
            game.tool = Tool::Big;
            Ok(game)
        }

        /// `IsFinished`
        pub fn is_finished(&self) -> bool {
            self.divination_count == 0
        }

        /// `PopulateItems()`
        pub fn populate_items(&mut self, cx: &mut Cx) -> bool {
            let mut kinds: Vec<ItemKind> = vec![ItemKind::Relic];
            for _ in 0..2 {
                kinds.push(ItemKind::Potion(PotionRarity::Common));
            }
            kinds.push(ItemKind::Potion(PotionRarity::Rare));
            kinds.push(ItemKind::CardReward(CardRarity::Common));
            kinds.push(ItemKind::CardReward(CardRarity::Uncommon));
            kinds.push(ItemKind::CardReward(CardRarity::Rare));
            kinds.push(ItemKind::Curse);
            for _ in 0..5 {
                kinds.push(ItemKind::Gold { is_big: false });
            }
            for _ in 0..2 {
                kinds.push(ItemKind::Gold { is_big: true });
            }
            let mut flag = true;
            for kind in kinds {
                let idx = self.items.len();
                self.items.push(Item { kind, position: (0, 0), subscriptions: 0 });
                // `flag = flag && item.PlaceItem(this)`: once a placement has failed, later items
                // are created but not placed.
                flag = flag && self.place_item(cx, idx);
            }
            // `item.Revealed += OnItemRevealed` for everything in `_items`, earlier attempts included.
            for item in self.items.iter_mut() {
                item.subscriptions += 1;
            }
            flag
        }

        /// `CrystalSphereItem.PlaceItem(game)`
        fn place_item(&mut self, cx: &mut Cx, idx: usize) -> bool {
            let size = self.items[idx].kind.size();
            let mut list: Vec<(i32, i32)> = Vec::new();
            for i in 0..SIZE {
                for j in 0..SIZE {
                    if self.can_place_here(size, i, j) {
                        list.push((i, j));
                    }
                }
            }
            if list.is_empty() {
                return false;
            }
            let position = event::with_rng(cx, |r| r.next_item(&list)).expect("position");
            self.items[idx].position = position;
            for k in 0..size.0 {
                for l in 0..size.1 {
                    let (num, num2) = ((position.0 + k) as usize, (position.1 + l) as usize);
                    // CrystalSphereCell.SetItem
                    assert!(self.cell_item[num][num2].is_none(), "An item already occupies this cell");
                    self.cell_item[num][num2] = Some(idx);
                }
            }
            true
        }

        /// `CrystalSphereItem.CanPlaceHere(grid, x, y)`
        fn can_place_here(&self, size: (i32, i32), x: i32, y: i32) -> bool {
            for i in 0..size.0 {
                for j in 0..size.1 {
                    let num = x + i;
                    let num2 = y + j;
                    if num < 0 || num >= SIZE {
                        return false;
                    }
                    if num2 < 0 || num2 >= SIZE {
                        return false;
                    }
                    if !self.hidden[num as usize][num2 as usize] {
                        return false;
                    }
                    if self.cell_item[num as usize][num2 as usize].is_some() {
                        return false;
                    }
                }
            }
            true
        }

        /// `SetTool(tool)`
        pub fn set_tool(&mut self, tool: Tool) {
            self.tool = tool;
        }

        /// `CellClicked(clickedCell)`. Completion (`_completionSource.SetResult()`) is the caller's
        /// check of [`Minigame::is_finished`].
        pub fn cell_clicked(&mut self, cx: &mut Cx, x: i32, y: i32) -> R {
            self.divination_count -= 1;
            if self.tool != Tool::Big {
                self.clear_cell(cx, x, y)?;
            } else {
                for item in adjacent_cells(x, y) {
                    self.clear_cell(cx, item.0, item.1)?;
                }
            }
            Ok(())
        }

        /// `ClearCell(x, y)`
        fn clear_cell(&mut self, cx: &mut Cx, x: i32, y: i32) -> R {
            assert!(x >= 0 && x < SIZE && y >= 0 && y < SIZE, "[{x},{y}] is not a valid cell on this grid");
            let (ux, uy) = (x as usize, y as usize);
            if !self.hidden[ux][uy] {
                return Ok(());
            }
            self.hidden[ux][uy] = false;
            if let Some(item) = self.cell_item[ux][uy] {
                if self.are_all_occupied_cells_clear(item) {
                    self.reveal_item(cx, item)?;
                }
            }
            Ok(())
        }

        /// `AreAllOccupiedCellsClear(item)`
        fn are_all_occupied_cells_clear(&self, item: usize) -> bool {
            let it = &self.items[item];
            let size = it.kind.size();
            for i in 0..size.0 {
                for j in 0..size.1 {
                    let num = it.position.0 + i;
                    let num2 = it.position.1 + j;
                    if self.hidden[num as usize][num2 as usize] {
                        return false;
                    }
                }
            }
            true
        }

        /// `item.RevealItem(owner)`
        fn reveal_item(&mut self, cx: &mut Cx, item: usize) -> R {
            let me = event::owner(cx.g);
            // base: `Revealed?.Invoke(this)` -> `OnItemRevealed` once per subscription.
            for _ in 0..self.items[item].subscriptions {
                self.revealed.push(item);
            }
            if self.items[item].kind == ItemKind::Curse {
                // CrystalSphereCurse.RevealItem
                CardPileCmd::add_curse_to_deck(cx, me, CardId::Doubt)?;
            }
            Ok(())
        }

        /// `CompleteMinigame()` -> `OneOffSynchronizer.OfferCrystalSphereRewards(owner, _revealed, Rng)`
        pub fn complete(&self, cx: &mut Cx) -> R {
            let me = event::owner(cx.g);
            let mut list: Vec<Reward> = Vec::new();
            for &i in &self.revealed {
                // `r.ToReward(owner, rng)`; the curse has none.
                match self.items[i].kind {
                    ItemKind::Relic => list.push(Reward::random_relic().with_rng(RngSel::Event)),
                    ItemKind::Potion(rarity) => {
                        let items: Vec<PotionId> = relic_bag::potion_options(cx.g, me, &[]).into_iter().filter(|p| p.def().rarity == rarity).collect();
                        let potion = event::with_rng(cx, |r| r.next_item(&items)).expect("rng.NextItem(items).ToMutable()");
                        list.push(Reward::potion(potion).with_rng(RngSel::Event));
                    }
                    ItemKind::CardReward(rarity) => {
                        let pool = cx.player(me).character.def().card_pool.expect("card pool");
                        let options = CardCreationOptions::pools(vec![pool], CardCreationSource::Other, CardRarityOddsType::Uniform, CardFilter::Rarity(rarity))
                            .with_rng_override(RngSel::Event);
                        list.push(Reward::cards(options, 3));
                    }
                    ItemKind::Curse => {}
                    ItemKind::Gold { is_big } => {
                        // `Amount`: `_smallAmount` / `_largeAmount`
                        let amount = if is_big { 30 } else { 10 };
                        list.push(Reward::gold(amount).with_rng(RngSel::Event));
                    }
                }
            }
            rewards::offer_custom(cx, me, list)
        }

        /// The hidden cells, the only ones that can be clicked (`NCrystalSphereCell` ignores the
        /// mouse and focus once its cell is uncovered), in `cells[x, y]` order.
        pub fn hidden_cells(&self) -> Vec<(i32, i32)> {
            let mut out = Vec::new();
            for x in 0..SIZE {
                for y in 0..SIZE {
                    if self.hidden[x as usize][y as usize] {
                        out.push((x, y));
                    }
                }
            }
            out
        }

        /// What the screen shows, as the request's structured board (`ChoiceRequest::board`).
        pub fn board(&self) -> Board {
            let mut cells = Vec::with_capacity(N * N);
            for y in 0..N {
                for x in 0..N {
                    cells.push(if self.hidden[x][y] {
                        BoardCell::Hidden
                    } else {
                        match self.cell_item[x][y] {
                            Some(i) => BoardCell::Item(self.items[i].kind.board_item()),
                            None => BoardCell::Empty,
                        }
                    });
                }
            }
            Board {
                width: N as u8,
                height: N as u8,
                cells,
                divinations_left: self.divination_count,
                tool: if self.tool == Tool::Big { BoardTool::Big } else { BoardTool::Small },
            }
        }

        /// A textual rendering of the grid (tests, debugging): 11 rows (y) of 11 characters (x) joined by `/`: `#` fog, `.` an
        /// uncovered empty cell, otherwise the [`ItemKind::symbol`] of the item lying there.
        pub fn view(&self) -> String {
            let mut s = String::new();
            for y in 0..N {
                if y > 0 {
                    s.push('/');
                }
                for x in 0..N {
                    s.push(if self.hidden[x][y] {
                        '#'
                    } else {
                        match self.cell_item[x][y] {
                            Some(i) => self.items[i].kind.symbol(),
                            None => '.',
                        }
                    });
                }
            }
            s
        }
    }

    /// Page key of the minigame screen.
    pub const PAGE: &str = "CRYSTAL_SPHERE.minigame";
    /// Label of the option that switches to the small divination tool (`SetSmallDivination`).
    pub const TOOL_SMALL: &str = "CRYSTAL_SPHERE.minigame.TOOL_SMALL";
    /// Label of the option that switches to the big divination tool (`SetBigDivination`).
    pub const TOOL_BIG: &str = "CRYSTAL_SPHERE.minigame.TOOL_BIG";

    /// `PlayMinigame()`: the screen. Each decision is either a switch to the other divination tool
    /// (option 0) or a click on a hidden cell (`ChoiceItem::Cell`, in `cells[x, y]` order). The page key
    /// is [`PAGE`]; the screen's state (grid, divinations left, tool) is the request's `board`.
    /// When the last divination is spent the uncovered items are offered as rewards.
    pub fn play_minigame(cx: &mut Cx, game: &mut Minigame) -> R {
        let me = event::owner(cx.g);
        while !game.is_finished() {
            let cells = game.hidden_cells();
            let mut items: Vec<ChoiceItem> = Vec::with_capacity(cells.len() + 1);
            items.push(ChoiceItem::Text(if game.tool == Tool::Big { TOOL_SMALL } else { TOOL_BIG }.to_string()));
            for (x, y) in &cells {
                items.push(ChoiceItem::Cell { x: *x as u8, y: *y as u8 });
            }
            // `NCrystalSphereScreen.UpdateDivinationsLeft`: `_divinationsRemainLoc.Add("Count", DivinationCount)`
            // (`CRYSTAL_SPHERE.minigame.divinationsRemain`). Display only.
            event::set_str_var(cx.g, "Count", game.divination_count.to_string());
            let req = ChoiceRequest {
                player: me,
                kind: SelectKind::Options,
                cards: Vec::new(),
                option_count: items.len() as u16,
                min: 1,
                max: 1,
                can_skip: false,
                source: None,
                prompt: Prompt::None,
                pile: PileType::None,
                groups: Vec::new(),
                items,
                page: Some(PAGE.to_string()),
                board: Some(Box::new(game.board())),
            };
            let pick = cx.choose(req)?[0] as usize;
            if pick == 0 {
                game.set_tool(if game.tool == Tool::Big { Tool::Small } else { Tool::Big });
            } else {
                let (x, y) = cells[pick - 1];
                game.cell_clicked(cx, x, y)?;
            }
        }
        game.complete(cx)
    }
}

// DROPPED: `IsDeterministic`, hover tips, `NCrystalSphereScreen` and its
// dialogue. The screen's proceed button (`ProceedFromTerminalRewardsScreen`) is the event's ordinary end.
impl EventBehavior for CrystalSphere {
    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Gold >= 100)`
        if g.player_ids().all(|p| g.player(p).gold >= 100) {
            return g.act_index > 0;
        }
        false
    }

    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "UncoverFutureCost", dec!(50));
        event::set_var(cx.g, "UncoverFutureProphesizeCount", dec!(3));
        event::set_var(cx.g, "PaymentPlanCount", dec!(6));
        event::set_str_var(cx.g, "CurseTitle", CardId::Debt.title());
        let roll = event::with_rng(cx, |r| r.next_int_range(1, 50));
        let cost = event::var(cx.g, "UncoverFutureCost") + Dec::from_i32(roll);
        event::set_var(cx.g, "UncoverFutureCost", cost);
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options =
            [EventOption::new("CRYSTAL_SPHERE.pages.INITIAL.options.UNCOVER_FUTURE"), EventOption::new("CRYSTAL_SPHERE.pages.INITIAL.options.PAYMENT_PLAN")];
        match event::choose_option(cx, me, "CRYSTAL_SPHERE.pages.INITIAL.description", &options)? {
            0 => {
                // UncoverFuture
                let cost = event::var(cx.g, "UncoverFutureCost");
                PlayerCmd::lose_gold(cx, me, cost)?;
                let mut game = minigame::Minigame::new(cx, 3)?;
                minigame::play_minigame(cx, &mut game)?;
            }
            _ => {
                // PaymentPlan
                CardPileCmd::add_curse_to_deck(cx, me, CardId::Debt)?;
                let mut game = minigame::Minigame::new(cx, 6)?;
                minigame::play_minigame(cx, &mut game)?;
            }
        }
        event::finish(cx, "CRYSTAL_SPHERE.pages.FINISH.description")
    }
}
