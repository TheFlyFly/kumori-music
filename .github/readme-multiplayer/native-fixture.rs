//! Isolated native window fixture descended from the documented v0.1.8
//! Windows capture. Never constructs App, Player or a NetEase session.
use super::*;
use std::fs;
use std::path::Path;
use crate::lan_room::{ChatMessage, Member};
use super::super::lan_room as room;
use room::multiplayer_fixture as room_shot;

const DEMO_DPI: i32 = 96;
const W: i32 = 1120;
const H: i32 = 748;
const FIRST: u64 = 81_000;
const DEAL: usize = 2;
const WORDS: [&str; 10] = [
    "雾过港口", "低空航线", "夜色磁带", "橘色海岸", "晴空留声",
    "河湾来信", "白昼降落", "玻璃花园", "晚风地图", "北纬微光",
];

unsafe extern "system" fn fixture_window(hwnd: HWND, msg:u32, w:WPARAM, l:LPARAM)->LRESULT {
    if msg==WM_COMMAND && w as u16 as i32==LISTEN_ROOM && w>>16==BN_CLICKED as usize {
        let _ = room::open(hwnd,true,WM_APP+23);
        return 0;
    }
    super::super::window_proc(hwnd,msg,w,l)
}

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
        lpfnWndProc: Some(fixture_window),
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



unsafe fn new_surface(hwnd: HWND, w: i32, h: i32) -> ArtSurface {
    let reference = GetDC(hwnd);
    assert!(!reference.is_null());
    let result = ArtSurface::new(reference, w, h).expect("create native DIB");
    ReleaseDC(hwnd, reference);
    result
}
fn banner_caption(stage: &str) -> String {
    format!("一起听  ·  {stage}")
}
unsafe fn save_stage(owner: HWND, target: &ArtSurface, out: &Path, name: &str, stage: &str, want_room: bool) {
    let bounds = RECT { right: target.width, bottom: target.height, ..Default::default() };
    paint_view(target.dc, bounds, false, None, true);
    page_transition::paint_children(owner, target.dc, bounds);
    if want_room {
        let room = room_shot::window(owner);
        assert_ne!(IsWindowVisible(room), 0);
        let mut r = RECT::default();
        assert_ne!(GetClientRect(room, &mut r), 0);
        assert!(r.right <= target.width - 40 && r.bottom <= target.height - 64);
        let overlay = new_surface(room, r.right, r.bottom);
        room_shot::surface(room, overlay.dc, r);
        page_transition::paint_children(room, overlay.dc, r);
        room_shot::list_contents(room, overlay.dc);
        let (x,y) = ((target.width-r.right)/2, (target.height-64-r.bottom)/2);
        assert_ne!(BitBlt(target.dc,x,y,r.right,r.bottom,overlay.dc,0,0,SRCCOPY), 0);
    } else {
        // A small editorial outline points at the real native earphone button.
        let button = GetDlgItem(owner, LISTEN_ROOM);
        let mut r = RECT::default();
        assert_ne!(GetWindowRect(button,&mut r),0);
        MapWindowPoints(null_mut(), owner, (&mut r as *mut RECT).cast::<POINT>(), 2);
        let pen = CreatePen(PS_SOLID, 2, rgb(245,130,178));
        let oldp = SelectObject(target.dc,pen);
        let oldb = SelectObject(target.dc,GetStockObject(NULL_BRUSH));
        Ellipse(target.dc,r.left-2,r.top-2,r.right+2,r.bottom+2);
        SelectObject(target.dc,oldb);
        SelectObject(target.dc,oldp);
        DeleteObject(pen);
    }

    let label_bg = RECT { left:0, top:target.height-42, right:target.width, bottom:target.height };
    fill(target.dc,&label_bg,BG);
    let (bold, small) = VISUAL.with_borrow(|v|(v.bold,v.small));
    text(target.dc,&banner_caption(stage),RECT {left:24, right:target.width-262,..label_bg},bold,TEXT,DT_LEFT);
    text(target.dc,"离线合成演示 · 无音轨",RECT{left:target.width-261,right:target.width-22,..label_bg},small,MUTED,DT_RIGHT);
    assert_ne!(GdiFlush(), 0);
    let pixels = std::slice::from_raw_parts(target.bits, (target.width*target.height*4) as usize);
    let rgb:Vec<_> = pixels.chunks_exact(4).flat_map(|p|[p[2],p[1],p[0]]).collect();
    assert!(rgb.windows(3).any(|w|w[0]!=w[1] || w[1]!=w[2]), "empty DIB");
    image::save_buffer(out.join(name),&rgb,target.width as u32,target.height as u32,image::ColorType::Rgb8).unwrap();
}

fn people() -> Vec<Member> {
    [(1,"风铃"),(2,"小雨"),(3,"港湾")].into_iter().map(|(id,nick)|Member {
        id,nick:nick.into(),netease_id:None,avatar:None,
    }).collect()
}
fn message(id:u64, who:u64, nick:&str, text:&str) -> ChatMessage {
    ChatMessage { id,member_id:who,nick:nick.into(),text:text.into() }
}

#[test]
#[ignore = "native Windows capture with fabricated data; not a network test"]
fn readme_capture_multiplayer() {
    let out = PathBuf::from(std::env::var_os("KUMORI_MULTIPLAYER_PNG").expect("capture directory"));
    fs::create_dir_all(&out).unwrap();
    unsafe {
        let owner = window();
        set_animation_preference(AnimationMode::Off);
        let ui = Native::new(owner,68);
        ui.theme(Appearance::Dark,Accent::Mint);
        let covers = seed(&ui);
        let now = Track {
            origin:Origin::Local(PathBuf::from("synthetic-demo.wav")),
            name:"最后一班慢车".into(),artist:"Kumori Studio".into(),
            album:"夜色磁带".into(),milliseconds:191_000,
            art:None,artists:Vec::new(),album_id:None,
        };
        ui.player(Some(&now),true,false,Mode::default(),true);
        ui.track_cover(Some(covers[DEAL].clone()));
        ui.progress(36_000,191_000,false);
        ui.repaint_layout(true);
        let mut client=RECT::default();
        assert_ne!(GetClientRect(owner,&mut client),0);
        let target=new_surface(owner,client.right,client.bottom);
        assert!(target.width>=980 && target.height>=640);
        save_stage(owner,&target,&out,"00-earphones.png","点击耳机，打开房间",false);

        SendMessageW(GetDlgItem(owner,LISTEN_ROOM),BM_CLICK,0,0);
        room::update(owner,&room::Model::default());
        save_stage(owner,&target,&out,"01-lobby.png","所有模式共用右下的加入入口，粘贴完整邀请",true);

        use room_shot::Mode as Demo;
        let help_host = |remote, addr: Option<&str>| room::Model {
            role:room::Role::Host, remote, is_creator:true, members:people(), self_id:1,
            host_epoch:Some(17), listen_addr:addr.map(|a| a.parse().unwrap()),
            can_invite:true, invitation:"[演示占位，无可用邀请]".into(), ..Default::default()
        };

        room_shot::select_mode(owner,Demo::Lan,true);
        save_stage(owner,&target,&out,"lan-01-host.png","局域网：连同一网络，选「局域网」创建",true);
        room_shot::verify_host(owner,Demo::Lan);
        room::update(owner,&help_host(false,None));
        save_stage(owner,&target,&out,"lan-02-share.png","房主点「复制邀请」，私发给同网好友",true);

        room_shot::select_mode(owner,Demo::Virtual,false);
        save_stage(owner,&target,&out,"vpn-01-mode.png","双方先加入同一虚拟网络，再选「虚拟组网」",true);
        room_shot::select_mode(owner,Demo::Virtual,true);
        save_stage(owner,&target,&out,"vpn-02-ip.png","房主只填本机虚拟 IPv4，端口可自动选",true);
        room_shot::verify_host(owner,Demo::Virtual);
        room::update(owner,&help_host(true,Some("192.0.2.24:52108")));
        save_stage(owner,&target,&out,"vpn-03-share.png","开房后复制完整邀请，好友在同一虚拟网加入",true);

        room_shot::select_mode(owner,Demo::Forward,false);
        save_stage(owner,&target,&out,"tcp-01-mode.png","已有 TCP 隧道（例如 Sakura），选择「TCP 转发」",true);
        room_shot::select_mode(owner,Demo::Forward,true);
        save_stage(owner,&target,&out,"tcp-02-fields.png","上方填实际本地映射目标，下方填公网域名与端口",true);
        room_shot::verify_host(owner,Demo::Forward);
        room::update(owner,&help_host(true,Some("127.0.0.1:48370")));
        save_stage(owner,&target,&out,"tcp-03-share.png","创建后复制完整邀请，不只发 Sakura 公网地址",true);

        room_shot::select_mode(owner,Demo::Split,false);
        save_stage(owner,&target,&out,"split-01-mode.png","仅同机 Minecraft Java 与一起听共用入口才选「端口分流」",true);
        room_shot::select_mode(owner,Demo::Split,true);
        save_stage(owner,&target,&out,"split-02-fields.png","打开分流器：公网入口不改，Sakura 本地目标默认 47389",true);
        room_shot::verify_splitter_button(owner);
        room_shot::verify_host(owner,Demo::Split);
        room::update(owner,&help_host(true,Some("127.0.0.1:48370")));
        save_stage(owner,&target,&out,"split-03-share.png","游戏玩家照常用公网地址；房客使用完整一起听邀请",true);


        let mut host = room::Model {
            role:room::Role::Host, remote:true, is_creator:true, members:people(),self_id:1,
            host_epoch:Some(17),messages:vec![
                message(1,2,"小雨","晚上好，大家都到啦。"),
                message(2,3,"港湾","窗外也在下雨，正好一起听。"),
            ], ..Default::default()
        };
        room::update(owner,&host);
        room_shot::chat(owner,"先听这一首，下首你们点。");
        host.messages.push(message(3,1,"风铃","先听这一首，下首你们点。"));
        room::update(owner,&host);
        save_stage(owner,&target,&out,"02-chat.png","看在线成员，边听边聊天",true);

        let mut guest=host.clone();
        guest.role=room::Role::Guest; guest.self_id=2; guest.is_creator=false; guest.host_epoch=None;
        room::update(owner,&guest);
        room_shot::request(owner);
        guest.requests=vec![room::Request { id:5,title:"海岸夜航".into() }];
        room::update(owner,&guest);
        save_stage(owner,&target,&out,"03-request.png","房客可申请播放自己选的歌",true);

        host.requests=guest.requests.clone();
        room::update(owner,&host);
        save_stage(owner,&target,&out,"04-review.png","房主批准或拒绝点歌",true);
        room_shot::approve(owner);
        host.requests.clear();
        host.queue.push("海岸夜航".into());
        host.messages.push(message(4,2,"小雨","收到，下一首见。"));
        room::update(owner,&host);
        ui.progress(44_000,191_000,false);
        save_stage(owner,&target,&out,"05-queue.png","通过的点歌加入共同播放队列",true);
        room::close(owner);
        DestroyWindow(owner);
    }
}

