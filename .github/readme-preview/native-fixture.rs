use super::*;
use std::fs;
use std::path::Path;

const DEMO_DPI: i32 = 96;
const W: i32 = 1120;
const H: i32 = 748;
const FIRST: u64 = 81_000;
const DEAL: usize = 2;
const PERIOD: u64 = 27;
const WORDS: [&str; 10] = [
    "雾过港口", "低空航线", "夜色磁带", "橘色海岸", "晴空留声",
    "河湾来信", "白昼降落", "玻璃花园", "晚风地图", "北纬微光",
];

unsafe fn window() -> HWND {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let common = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_LISTVIEW_CLASSES | ICC_BAR_CLASSES,
    };
    assert_ne!(InitCommonControlsEx(&common), 0);
    let instance = GetModuleHandleW(null());
    let class = windows_sys::w!("Kumori.Readme.NativeCapture");
    assert_ne!(RegisterClassW(&WNDCLASSW {
        lpszClassName: class,
        style: CS_DBLCLKS | CS_HREDRAW | CS_VREDRAW,
        hInstance: instance,
        lpfnWndProc: Some(super::super::window_proc),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hIcon: LoadIconW(instance, 101usize as *const u16),
        ..zeroed()
    }), 0);
    let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
    let ex = WS_EX_APPWINDOW | WS_EX_CONTROLPARENT;
    let mut r = RECT { right: W, bottom: H, ..Default::default() };
    assert_ne!(AdjustWindowRectExForDpi(&mut r, style, 0, ex, DEMO_DPI as u32), 0);
    let hwnd = CreateWindowExW(ex, class, windows_sys::w!("Kumori Music"), style, 24, 28,
        r.right - r.left, r.bottom - r.top, null_mut(), null_mut(), instance, null());
    assert!(!hwnd.is_null(), "Windows runner could not create the native HWND");
    ShowWindow(hwnd, SW_SHOWNORMAL);
    SetActiveWindow(hwnd); // Runner-owned window, not the user's workstation.
    assert_ne!(IsWindowVisible(hwnd), 0);
    hwnd
}

fn fake_cover(index: usize) -> Cover {
    // Original cover art rasterized for the demo with no external resources.
    const N: i32 = 300;
    let tones = [
        ([9., 26., 38.], [54., 191., 179.], [249., 220., 156.]),
        ([9., 21., 53.], [81., 109., 229.], [152., 205., 255.]),
        ([19., 17., 47.], [139., 51., 196.], [250., 179., 203.]),
        ([66., 25., 37.], [238., 104., 63.], [255., 234., 172.]),
        ([13., 43., 42.], [73., 154., 105.], [241., 220., 138.]),
        ([17., 27., 64.], [72., 113., 200.], [252., 178., 126.]),
        ([63., 28., 39.], [232., 134., 88.], [255., 235., 211.]),
        ([12., 44., 51.], [49., 162., 177.], [196., 242., 217.]),
        ([32., 24., 55.], [159., 83., 156.], [243., 200., 170.]),
        ([15., 26., 57.], [93., 144., 210.], [222., 240., 218.]),
    ];
    let (deep, middle, light) = tones[index];
    let seed = index as f32 + 0.25;
    let (cx, cy) = (0.35 + (seed * 0.73).sin() * 0.16, 0.32 + (seed * 0.91).cos() * 0.085);
    let radius = 0.125 + 0.025 * (seed * 0.7).sin();
    let opacity = |x: f32| x.clamp(0.0, 1.0);
    let lerp = |a: [f32;3], b: [f32;3], t: f32| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * opacity(t));
    let mut bgra = Vec::with_capacity((N*N*4) as usize);
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
            let horizon = 0.57 + 0.04 * (3.1*u+seed).sin();
            let d = ((u-cx).powi(2)+(v-cy).powi(2)).sqrt();
            let glow = ((radius-d)*5.0).exp().min(1.0)*0.26;
            let mut c = lerp(deep, middle, (v*1.13 + 0.22*(u*3.0+seed).cos()).max(0.0));
            c = lerp(c, light, glow);
            c = lerp(c, light, opacity((radius-d)*900.0)*0.94);
            let rings = (d*154.0 + (v*4.0).sin()*2.0).sin();
            if d > radius*1.11 && d < radius*1.75 {
                c = lerp(c, light, opacity(rings*12.0-11.2)*0.105);
            }
            for layer in 0..5 {
                let z = layer as f32;
                let height = horizon + 0.081*z +
                    (u*(8.0+z*1.21)+seed*0.97+z*0.49).sin()*(0.04 - z*0.004) +
                    (u*(18.0-z*1.20)+seed*0.63+z*0.49).cos()*0.020;
                let shade = lerp(deep, middle, (4.0-z)*0.094);
                c = lerp(c, shade, opacity((v-height)*540.0));
                c = lerp(c, light, opacity(1.0-(v-height).abs()*370.0)*0.16);
            }
            let vignette = 1.0 - 0.15 * ((u-0.5).powi(2)+(v-0.5).powi(2));
            bgra.extend([2,1,0].map(|i| (c[i]*vignette).clamp(0.,255.) as u8));
            bgra.push(255);
        }
    }
    Cover { width: N, height: N, bgra: bgra.into() }
}

fn art_ref(n: usize) -> String { format!("demo-cover-{n}") }

unsafe fn seed(ui: &Native) -> Vec<Cover> {
    let portraits: Vec<_> = (0..WORDS.len()).map(fake_cover).collect();
    ui.rows(Vec::new(), None, "", "", View::Home);
    ui.sections(["精选歌单", "继续探索"].into_iter().enumerate().map(|(row,title)| Section {
        title,
        columns: 5,
        tiles: (row*5..(row+1)*5).map(|i| covers::Tile {
            id: FIRST+i as u64, title: WORDS[i].into(),
            caption: ["Kumori 试听选集", "Kumori 原创演示"][row].into(),
            art: Some(art_ref(i)), target: TileTarget::Playlist(FIRST+i as u64),
        }).collect(),
    }).collect(), HomeFeed::Recommended);
    for (i,cover) in portraits.iter().enumerate() {
        ui.cover(FIRST+i as u64, art_ref(i), cover.clone());
    }
    portraits
}

fn demo_tracks() -> Vec<Track> {
    [
        ("最后一班慢车", 191000), ("沿街的风", 223000), ("没有寄出的信", 205000),
        ("深蓝时刻", 237000), ("退潮以北", 164000), ("玻璃上的光", 218000),
        ("灯塔记事", 197000), ("海线之后", 244000),
    ].into_iter().enumerate().map(|(i,(name,milliseconds))| Track {
        origin: Origin::NetEase(92_010 + i as u64),
        name: name.into(), artist: "Kumori Studio".into(),
        album: WORDS[DEAL].into(), milliseconds, art: None, artists: Vec::new(), album_id: None,
    }).collect()
}

fn demo_lines() -> Vec<LyricLine> {
    [
        ("沿着水声走过旧街", "Follow the water past the old street"),
        ("你把灯留在窗边", "You left a light by the window"),
        ("最后一班慢车越过桥面", "The last slow train crosses the bridge"),
        ("车窗映着半座蓝色的城", "Half a blue city fills the glass"),
        ("把未寄出的信折成小船", "Fold an unsent letter into a boat"),
        ("让它顺着灯影漂得更远", "Let it travel farther through the light"),
        ("岸边的风还带一点温度", "The breeze on the shore is still warm"),
        ("天亮以前请再等我一站", "Wait one more stop before daybreak"),
        ("我会在下一扇窗边醒来", "I'll wake up beside the next window"),
        ("把昨夜的星光带回来", "And bring back last night's starlight"),
    ].into_iter().enumerate().map(|(i,(text,translation))| LyricLine {
        milliseconds: 27000+i as u64 * 2800, text: text.into(), translation: translation.into(),
        reading: String::new(), kana: String::new(), japanese: false, spans: Vec::new(),
    }).collect()
}

unsafe fn surface(owner: HWND) -> ArtSurface {
    let mut bounds = RECT::default();
    assert_ne!(GetClientRect(owner, &mut bounds), 0);
    let refdc = GetDC(owner);
    assert!(!refdc.is_null());
    let result = ArtSurface::new(refdc, bounds.right, bounds.bottom).expect("create DIB");
    ReleaseDC(owner, refdc);
    result
}

unsafe fn render(owner: HWND, target: &ArtSurface, art: bool) {
    let bounds = RECT { right: target.width, bottom: target.height, ..Default::default() };
    paint_view(target.dc, bounds, false, None, art);
    page_transition::paint_children(owner, target.dc, bounds);
    assert_ne!(GdiFlush(), 0);
}

unsafe fn bytes(target: &ArtSurface) -> Vec<u8> {
    std::slice::from_raw_parts(target.bits, (target.width*target.height*4) as usize).to_vec()
}

fn save(dir: &Path, name: &str, buf: &[u8], width: i32, height: i32) {
    let path = dir.join(name);
    let rgb: Vec<_> = buf.chunks_exact(4).flat_map(|p| [p[2],p[1],p[0]]).collect();
    image::save_buffer(path, &rgb, width as u32, height as u32, image::ColorType::Rgb8).unwrap();
}

unsafe fn png(owner: HWND, target: &ArtSurface, dir: &Path, name: &str) -> Vec<u8> {
    render(owner,target,true);
    let buf = bytes(target);
    save(dir,name,&buf,target.width,target.height);
    buf
}

fn open_collection(ui: &Native, art: &Cover, tracks: &[Track]) {
    let first = FIRST+DEAL as u64;
    let info = music::Collection {
        title: WORDS[DEAL].into(), creator: "Playlist by Kumori Studio".into(),
        description: "夜归途中听的一张歌单。展示用曲目与封面。".into(),
        art: Some(art_ref(DEAL)), updated: String::new(), tracks: tracks.to_vec(),
        total: tracks.len(), remaining_ids: Vec::new(),
    };
    unsafe {
        ui.rows(Vec::new(), None, WORDS[DEAL], "", View::Online);
        ui.set_detail(info, first, tracks, false);
        ui.detail_cover(art.clone());
        ui.navigation(true, false);
    }
}

unsafe fn capture_live_cover(owner: HWND, target: &ArtSurface, dir: &Path, part: &str, count: usize) -> bool {
    if !cover_transition::running(owner) { return false; }
    for i in 0..count {
        render(owner,target,true);
        if !cover_transition::readme_capture_layer(owner, target.dc, i as u64*PERIOD) {
            cover_transition::cancel(owner);
            return false;
        }
        assert_ne!(GdiFlush(), 0);
        save(dir,&format!("{part}-{i:03}.png"),&bytes(target),target.width,target.height);
    }
    cover_transition::cancel(owner);
    true
}

fn offline_frames(
    dir: &Path, part: &str, direction: cover_motion::Direction, count: usize,
    gallery: &[u8], detail: &[u8], art: &Cover, size: [i32;2],
    card: cover_motion::CoverFrames, hero: cover_motion::Frame, body: cover_motion::Frame,
) {
    let mut canvas = gallery.to_vec();
    let mut previous = card.visible.edges;
    let mut composer = cover_pixels::Composer::default();
    let motion = cover_motion::Motion::new(direction);
    for i in 0..count {
        let sample = motion.at(Duration::from_millis(i as u64*PERIOD));
        let output = match cover_motion::shot(card,body,hero,sample) {
            cover_motion::Shot::Gallery => gallery,
            cover_motion::Shot::Detail => detail,
            cover_motion::Shot::Panel { frame, artwork } => {
                composer.render(size,&mut canvas,gallery,detail,previous,frame,artwork,
                    cover_pixels::Art::Image(cover_pixels::Picture { size:[art.width,art.height], bgra:&art.bgra }));
                previous=frame.edges;
                &canvas
            }
        };
        save(dir,&format!("{part}-{i:03}.png"),output,size[0],size[1]);
    }
}

#[test]
#[ignore = "only on an isolated Windows runner: writes anonymous product captures"]
fn readme_render_released_app() {
    let out = PathBuf::from(std::env::var_os("KUMORI_README_CAPTURE").expect("capture directory"));
    fs::create_dir_all(&out).unwrap();
    unsafe {
        let hwnd = window();
        set_animation_preference(AnimationMode::Always);
        let mut ui = Native::new(hwnd, 68);
        ui.theme(Appearance::Dark, Accent::Mint);
        let covers = seed(&ui);
        let tracks = demo_tracks();
        let mut now = tracks[0].clone();
        now.origin = Origin::Local(PathBuf::from("demo-audio.wav"));
        ui.player(Some(&now), true, false, Mode::default(), true);
        ui.track_cover(Some(covers[DEAL].clone()));
        ui.progress(35000, now.milliseconds, false);
        ui.repaint_layout(true);
        let target = surface(hwnd);
        let dims = [target.width, target.height];
        assert!(dims[0] >= 980 && dims[1] >= 640, "small canvas {dims:?}");
        let home = png(hwnd,&target,&out,"home.png");
        let (x,y) = VISUAL.with_borrow(|s| {
            let band = &grid(s).0[0];
            let card = &band.placements[DEAL];
            ((card.x+card.width/2)*s.dpi/96,(card.y+card.height/2)*s.dpi/96)
        });
        let click = (x | (y<<16)) as LPARAM;
        let (_,title,_,anchor) = ui.tile_hit(click).expect("real hit test");
        assert_eq!(title, WORDS[DEAL]);
        let anchor = anchor.expect("real cover anchor");
        let mut card = anchor.clicked.unwrap();
        let hero = VISUAL.with_borrow(|s| pages::arriving_art_frame(s, false));
        let bounds = page_transition::body_bounds(hwnd,false).unwrap();
        let body = cover_motion::Frame { edges:[bounds.left,bounds.top,bounds.right,bounds.bottom], diameter:0 };
        card.visible = card.visible.clipped_to(body.edges).unwrap();
        assert!(hero.width() > card.visible.width());
        assert!(hero.edges[0] < card.visible.edges[0]);
        ui.begin_gallery_cover(&anchor);
        open_collection(&ui,&covers[DEAL],&tracks);
        let open = capture_live_cover(hwnd,&target,&out,"open",15);
        let detail = png(hwnd,&target,&out,"playlist.png");
        render(hwnd,&target,false);
        let unpainted_detail = bytes(&target);
        if !open {
            offline_frames(&out,"open",cover_motion::Direction::Open,15,&home,&unpainted_detail,
                &covers[DEAL],dims,card,hero,body);
        }
        ui.begin_return_cover(&anchor);
        ui.close_detail();
        ui.rows(Vec::new(),None,"","",View::Home);
        ui.restore_gallery_cover_scroll(&anchor);
        ui.navigation(false,false);
        let close = capture_live_cover(hwnd,&target,&out,"close",21);
        if !close {
            offline_frames(&out,"close",cover_motion::Direction::Close,21,&home,&unpainted_detail,
                &covers[DEAL],dims,card,hero,body);
            save(&out,"close-000.png",&detail,dims[0],dims[1]);
        }

        let lines = demo_lines();
        ui.lyrics(&lines,Some(3));
        ui.toggle_lyrics();
        let lyrics = png(hwnd,&target,&out,"lyrics.png");
        assert_ne!(home, lyrics, "lyric client did not draw");
        let mut offset_range = [0,0];
        for (step,index) in [4_usize,5,6].into_iter().enumerate() {
            ui.update_lyrics(&lines,Some(index),true,LyricReading::default(),true,false);
            for i in 0..13 {
                let offset = lyric_follow::readme_capture_offset(hwnd,i as u64*PERIOD);
                offset_range[0]=offset_range[0].min(offset);
                offset_range[1]=offset_range[1].max(offset);
                ui.progress(lines[index].milliseconds + i as u64*PERIOD, now.milliseconds, false);
                png(hwnd,&target,&out,&format!("lyric-{step}-{i:03}.png"));
            }
        }
        let mut prefs=music::Preferences::default();
        prefs.equalizer.enabled=true;
        prefs.equalizer.gains=[0,3,4,1,-1,1,2,3,1,0];
        let eq=if let Some(eq_window)=settings::readme_equalizer(hwnd,&prefs) {
            let eq=surface(eq_window);
            let dc=GetDC(eq_window);
            let ok=BitBlt(eq.dc,0,0,eq.width,eq.height,dc,0,0,SRCCOPY)!=0;
            ReleaseDC(eq_window,dc);
            GdiFlush();
            if ok { save(&out,"equalizer.png",&bytes(&eq),eq.width,eq.height); }
            DestroyWindow(eq_window);
            ok
        } else {false};
        let meta = serde_json::json!({
            "app":"Kumori Music", "version":env!("CARGO_PKG_VERSION"),
            "fixture":"fresh process, no App::new, no profiles, no network or external art",
            "client_size":dims, "period_ms":PERIOD, "cover_open_uses_native_overlay":open,
            "cover_close_uses_native_overlay":close, "lyric_scroll_offset_range":offset_range,
            "equalizer_window_client_captured":eq, "capture":"Kumori Win32 client GDI pixels",
        });
        fs::write(out.join("capture.json"),serde_json::to_vec_pretty(&meta).unwrap()).unwrap();
        println!("README_CAPTURE {meta}");
        assert_ne!(offset_range[0],offset_range[1],"real lyric-follow timer did not move");
        DestroyWindow(hwnd);
    }
}
