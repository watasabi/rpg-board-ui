// Impede que uma janela de console extra se abra no Windows em produção.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    rpg_board_desktop_lib::run();
}
