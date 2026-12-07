import "animais" as source;
const TITLE = "Owl mascot";
const STYLE = "studio";
const VIEWS = ["front","side","three_quarter"];
const NOTES = ["Ported from the source mascot geometry"];
fn build() {
    let m=join(source::owl());
    m.move(0,-m.bounds()[0].y,0)
}
