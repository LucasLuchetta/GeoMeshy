import "rpg_kit" as kit;
import "ash_knight" as knight;
const TITLE = "Ash Knight - Volcanic Ruins";
const STYLE = "toon";
const VIEWS = ["game","front","top"];
fn build() { join([kit::df_ruins(), knight::build().move(0,0.25,0)]) }
