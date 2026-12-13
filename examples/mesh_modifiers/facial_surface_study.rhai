// Parametric facial geometry study, not a character library.
const TITLE = "Facial surface engine - stylized study";
const STYLE = "toon";
fn build(){
    let o=#{width:0.24,height:0.28,depth:0.22,jaw:1.15,cheek:0.85,brow:1.0,
        nose:1.15,eye_open:0.48,mouth_open:0.12,segments:64,rows:32,
        skin:0xc99570,lips:0x9b5f49,iris:0x5c492d};
    facial_surface(o).move(0,0.08,0)
}
