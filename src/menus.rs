use gpui::{Action, App, Entity, Menu, MenuItem};
use gpui_component::GlobalState;
use gpui_component::input::{Copy, Cut, Paste, Redo, Search, SelectAll, Undo};
use gpui_component::menu::AppMenuBar;
use gpui_component::native_menu::NativeMenu;

use crate::actions::*;
use crate::language::{SyntaxLanguage, for_each_syntax_lang};
use crate::view_options::ViewOptions;

pub fn set_menus(view: ViewOptions, menu_bar: &Entity<AppMenuBar>, cx: &mut App) {
    cx.set_menus(build_menus(view));
    let owned = build_menus(view).into_iter().map(Menu::owned).collect();
    GlobalState::global_mut(cx).set_app_menus(owned);
    menu_bar.update(cx, |menu_bar, cx| menu_bar.reload(cx));
}

pub fn context_menu(menu: NativeMenu, has_selection: bool, view: ViewOptions) -> NativeMenu {
    let action = |action: &dyn Action| action.boxed_clone();
    let syntax_submenu = build_syntax_submenu(view.language);

    menu.menu("Undo", action(&Undo))
        .menu("Redo", action(&Redo))
        .separator()
        .menu_with_disabled("Cut", !has_selection, action(&Cut))
        .menu_with_disabled("Copy", !has_selection, action(&Copy))
        .menu("Paste", action(&Paste))
        .menu("Select All", action(&SelectAll))
        .separator()
        .menu("Find", action(&Search))
        .separator()
        .submenu("Syntax", syntax_submenu)
        .separator()
        .submenu(
            "View",
            NativeMenu::new()
                .menu_with_check(
                    "Line Numbers",
                    view.line_numbers,
                    action(&ToggleLineNumbers),
                )
                .menu_with_check("Status Bar", view.status_bar, action(&ToggleStatusBar))
                .menu_with_check("Word Wrap", view.word_wrap, action(&ToggleWordWrap))
                .separator()
                .menu("Zoom In", action(&ZoomIn))
                .menu("Zoom Out", action(&ZoomOut))
                .menu("Reset Zoom", action(&ZoomReset)),
        )
}

fn menu(name: &'static str, items: Vec<MenuItem>) -> Menu {
    Menu {
        name: name.into(),
        items,
        disabled: false,
    }
}

fn build_menus(view: ViewOptions) -> Vec<Menu> {
    let mut syntax_items = Vec::new();
    push_syntax_menu_items(&mut syntax_items, view.language);

    vec![
        menu("Plainy", vec![MenuItem::action("Quit", Quit)]),
        menu(
            "Edit",
            vec![
                MenuItem::action("Undo", Undo),
                MenuItem::action("Redo", Redo),
                MenuItem::separator(),
                MenuItem::action("Cut", Cut),
                MenuItem::action("Copy", Copy),
                MenuItem::action("Paste", Paste),
                MenuItem::separator(),
                MenuItem::action("Select All", SelectAll),
                MenuItem::action("Find", Search),
            ],
        ),
        menu(
            "View",
            vec![
                MenuItem::action("Line Numbers", ToggleLineNumbers).checked(view.line_numbers),
                MenuItem::action("Status Bar", ToggleStatusBar).checked(view.status_bar),
                MenuItem::action("Word Wrap", ToggleWordWrap).checked(view.word_wrap),
                MenuItem::separator(),
                MenuItem::action("Zoom In", ZoomIn),
                MenuItem::action("Zoom Out", ZoomOut),
                MenuItem::action("Reset Zoom", ZoomReset),
            ],
        ),
    ]
}

fn push_syntax_menu_items(items: &mut Vec<MenuItem>, selected: SyntaxLanguage) {
    macro_rules! push_items {
        ($items:ident, $selected:ident, $(($lang:expr, $action:expr)),* $(,)?) => {
            $(
                $items.push(
                    MenuItem::action($lang.label(), $action).checked($lang == $selected),
                );
            )*
        };
    }
    for_each_syntax_lang!(push_items, items, selected);
}

fn build_syntax_submenu(selected: SyntaxLanguage) -> NativeMenu {
    let mut submenu = NativeMenu::new();
    macro_rules! push_native {
        ($menu:ident, $selected:ident, $(($lang:expr, $action:expr)),* $(,)?) => {
            $(
                $menu = $menu.menu_with_check(
                    $lang.label(),
                    $selected == $lang,
                    $action.boxed_clone(),
                );
            )*
        };
    }
    for_each_syntax_lang!(push_native, submenu, selected);
    submenu
}
