import "animais" as source;
const TITLE = "Turtle mascot";
const STYLE = "studio";
const VIEWS = ["front","side","three_quarter"];
const NOTES = ["Ported from the source mascot geometry"];
fn build() {
    let m=join(source::turtle());
    m.move(0,-m.bounds()[0].y,0)
}
