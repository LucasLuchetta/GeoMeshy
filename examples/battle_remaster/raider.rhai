// The raider alone, for close checks.
import "battle" as battle;
const MATERIALS = battle::MATERIALS;
const STYLE = "anime";
fn build() { [battle::raider("raider", vary("pose", "guard"))] }
