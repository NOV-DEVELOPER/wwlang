use crate::{
    parser::{Expr, Program, Stmt},
    Error, Span,
};

const WW_BLOCK_ON: &str = r#"
fn ww_block_on<F: std::future::Future>(future: F) -> F::Output {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    unsafe fn clone(_: *const ()) -> RawWaker { RawWaker::new(std::ptr::null(), &VTABLE) }
    unsafe fn no_op(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, no_op, no_op, no_op);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop { match future.as_mut().poll(&mut context) { Poll::Ready(value) => return value, Poll::Pending => std::thread::yield_now() } }
}
"#;

const WW_HOST: &str = r#"
#[allow(dead_code)] mod __ww_host {
    pub fn string_copy(value: &str) -> String { value.to_owned() }
    pub fn file_exists(path: &str) -> bool { std::path::Path::new(path).exists() }
    pub fn file_read_text(path: &str) -> String { std::fs::read_to_string(path).unwrap_or_default() }
    pub fn file_write_text(path: &str, text: &str) -> bool { std::fs::write(path, text).is_ok() }
    pub fn file_append_text(path: &str, text: &str) -> bool { use std::io::Write; std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f|f.write_all(text.as_bytes())).is_ok() }
    pub fn file_remove(path: &str) -> bool { std::fs::remove_file(path).is_ok() }
    pub fn file_copy(from: &str, to: &str) -> bool { std::fs::copy(from, to).is_ok() }
    pub fn file_rename(from: &str, to: &str) -> bool { std::fs::rename(from, to).is_ok() }
    pub fn file_remove_dir(path: &str) -> bool { std::fs::remove_dir_all(path).is_ok() }
    pub fn file_create_dir(path: &str) -> bool { std::fs::create_dir_all(path).is_ok() }
    pub fn os_cwd() -> String { std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default() }
    pub fn os_env(name: &str) -> String { std::env::var(name).unwrap_or_default() }
    pub fn os_arg(index: i64) -> String { std::env::args().skip(1).nth(index.max(0) as usize).unwrap_or_default() }
    pub fn os_platform() -> String { std::env::consts::OS.to_string() }
    pub fn os_exit(code: i64) -> ! { std::process::exit(code as i32) }
    #[cfg(windows)] pub fn gui_message_box(title: &str, message: &str) -> bool { use std::ffi::c_void; #[link(name="user32")] extern "system" { fn MessageBoxW(hwnd:*mut c_void,text:*const u16,caption:*const u16,flags:u32)->i32; } let t:Vec<u16>=message.encode_utf16().chain(Some(0)).collect();let c:Vec<u16>=title.encode_utf16().chain(Some(0)).collect();unsafe{MessageBoxW(std::ptr::null_mut(),t.as_ptr(),c.as_ptr(),0)!=0} }
    #[cfg(not(windows))] pub fn gui_message_box(title:&str,message:&str)->bool { println!("{title}: {message}"); true }
    #[cfg(windows)] pub fn gui_confirm(title:&str,message:&str)->bool { use std::ffi::c_void; #[link(name="user32")] extern "system" { fn MessageBoxW(hwnd:*mut c_void,text:*const u16,caption:*const u16,flags:u32)->i32; } let t:Vec<u16>=message.encode_utf16().chain(Some(0)).collect();let c:Vec<u16>=title.encode_utf16().chain(Some(0)).collect();unsafe{MessageBoxW(std::ptr::null_mut(),t.as_ptr(),c.as_ptr(),4|32)==6} }
    #[cfg(not(windows))] pub fn gui_confirm(title:&str,message:&str)->bool { println!("{title}: {message}"); false }
    #[cfg(windows)] pub fn audio_beep(frequency:i64,duration:i64)->bool { #[link(name="kernel32")] extern "system" { fn Beep(frequency:u32,duration:u32)->i32; } unsafe{Beep(frequency.clamp(37,32767) as u32,duration.clamp(1,60000) as u32)!=0} }
    #[cfg(not(windows))] pub fn audio_beep(_frequency:i64,_duration:i64)->bool { print!("\x07"); true }
    #[cfg(windows)] pub fn audio_play_wav(path:&str)->bool { use std::ffi::c_void; #[link(name="winmm")] extern "system" { fn PlaySoundW(sound:*const u16,module:*mut c_void,flags:u32)->i32; } let p:Vec<u16>=path.encode_utf16().chain(Some(0)).collect();unsafe{PlaySoundW(p.as_ptr(),std::ptr::null_mut(),0x00020001)!=0} }
    #[cfg(not(windows))] pub fn audio_play_wav(_path:&str)->bool { false }
    #[cfg(windows)] pub fn audio_stop()->bool { use std::ffi::c_void; #[link(name="winmm")] extern "system" { fn PlaySoundW(sound:*const u16,module:*mut c_void,flags:u32)->i32; } unsafe{PlaySoundW(std::ptr::null(),std::ptr::null_mut(),0)!=0} }
    #[cfg(not(windows))] pub fn audio_stop()->bool { false }
    #[cfg(windows)] pub fn input_key_down(key:i64)->bool { #[link(name="user32")] extern "system" { fn GetAsyncKeyState(key:i32)->i16; } unsafe{(GetAsyncKeyState(key as i32) as u16 & 0x8000)!=0} }
    #[cfg(not(windows))] pub fn input_key_down(_key:i64)->bool { false }
    pub fn time_now_ms()->i64 { static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); START.get_or_init(std::time::Instant::now).elapsed().as_millis().min(i64::MAX as u128) as i64 }
    pub fn time_sleep(ms:i64) { std::thread::sleep(std::time::Duration::from_millis(ms.clamp(0,86400000) as u64)); }
    pub fn network_get_text(url:&str)->String { let curl=if cfg!(windows){"curl.exe"}else{"curl"};std::process::Command::new(curl).args(["--fail","--location","--silent","--show-error",url]).output().ok().filter(|o|o.status.success()).map(|o|String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default() }
    pub fn network_tcp_connect(host:&str,port:i64,timeout_ms:i64)->bool { use std::net::{TcpStream,ToSocketAddrs};(host,port.clamp(1,65535) as u16).to_socket_addrs().ok().and_then(|mut a|a.next()).is_some_and(|addr|TcpStream::connect_timeout(&addr,std::time::Duration::from_millis(timeout_ms.clamp(1,60000) as u64)).is_ok()) }
    #[cfg(windows)] mod native_window {
        use std::ffi::c_void;
        use std::sync::atomic::{AtomicPtr, Ordering};
        type Hwnd = *mut c_void;
        #[repr(C)] struct WndClass { style:u32, proc:Option<unsafe extern "system" fn(Hwnd,u32,usize,isize)->isize>, cls_extra:i32, wnd_extra:i32, instance:Hwnd, icon:Hwnd, cursor:Hwnd, background:Hwnd, menu:*const u16, name:*const u16 }
        #[repr(C)] struct Msg { hwnd:Hwnd, message:u32, wparam:usize, lparam:isize, time:u32, point:[i32;2], private:u32 }
        #[repr(C)] struct Rect { left:i32, top:i32, right:i32, bottom:i32 }
        static HWND: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
        unsafe extern "system" fn wnd_proc(hwnd:Hwnd,msg:u32,wparam:usize,lparam:isize)->isize { if msg==0x0002 { unsafe { PostQuitMessage(0); } return 0; } unsafe { DefWindowProcW(hwnd,msg,wparam,lparam) } }
        #[link(name="user32")] unsafe extern "system" { fn GetModuleHandleW(name:*const u16)->Hwnd; fn RegisterClassW(class:*const WndClass)->u16; fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:Hwnd,instance:Hwnd,param:*mut c_void)->Hwnd; fn ShowWindow(hwnd:Hwnd,cmd:i32)->i32; fn UpdateWindow(hwnd:Hwnd)->i32; fn DefWindowProcW(hwnd:Hwnd,msg:u32,wparam:usize,lparam:isize)->isize; fn PostQuitMessage(code:i32); fn PeekMessageW(msg:*mut Msg,hwnd:Hwnd,min:u32,max:u32,remove:u32)->i32; fn TranslateMessage(msg:*const Msg)->i32; fn DispatchMessageW(msg:*const Msg)->isize; fn IsWindow(hwnd:Hwnd)->i32; fn DestroyWindow(hwnd:Hwnd)->i32; fn SetWindowTextW(hwnd:Hwnd,title:*const u16)->i32; fn GetDC(hwnd:Hwnd)->Hwnd; fn ReleaseDC(hwnd:Hwnd,dc:Hwnd)->i32; fn GetClientRect(hwnd:Hwnd,rect:*mut Rect)->i32; }
        #[link(name="gdi32")] unsafe extern "system" { fn CreateSolidBrush(color:u32)->Hwnd; fn FillRect(dc:Hwnd,rect:*const Rect,brush:Hwnd)->i32; fn FrameRect(dc:Hwnd,rect:*const Rect,brush:Hwnd)->i32; fn DeleteObject(object:Hwnd)->i32; fn CreatePen(style:i32,width:i32,color:u32)->Hwnd; fn SelectObject(dc:Hwnd,obj:Hwnd)->Hwnd; fn MoveToEx(dc:Hwnd,x:i32,y:i32,old:*mut i32)->i32; fn LineTo(dc:Hwnd,x:i32,y:i32)->i32; fn SetBkMode(dc:Hwnd,mode:i32)->i32; fn SetTextColor(dc:Hwnd,color:u32)->u32; fn TextOutW(dc:Hwnd,x:i32,y:i32,text:*const u16,len:i32)->i32; }
        fn wide(value:&str)->Vec<u16> { value.encode_utf16().chain(Some(0)).collect() }
        fn color(r:i64,g:i64,b:i64)->u32 { (r.clamp(0,255) as u32)|((g.clamp(0,255) as u32)<<8)|((b.clamp(0,255) as u32)<<16) }
        pub fn open(title:&str,width:i64,height:i64)->bool { if is_open(){return true;} let class=wide("WWNativeWindow");let title=wide(title);let instance=unsafe{GetModuleHandleW(std::ptr::null())};let spec=WndClass{style:0,proc:Some(wnd_proc),cls_extra:0,wnd_extra:0,instance,icon:std::ptr::null_mut(),cursor:std::ptr::null_mut(),background:std::ptr::null_mut(),menu:std::ptr::null(),name:class.as_ptr()};unsafe{RegisterClassW(&spec);}let hwnd=unsafe{CreateWindowExW(0,class.as_ptr(),title.as_ptr(),0x00CF0000,0x80000000u32 as i32,0x80000000u32 as i32,width.clamp(160,8192) as i32,height.clamp(120,8192) as i32,std::ptr::null_mut(),std::ptr::null_mut(),instance,std::ptr::null_mut())};if hwnd.is_null(){return false;}HWND.store(hwnd,Ordering::SeqCst);unsafe{ShowWindow(hwnd,5);UpdateWindow(hwnd);}true }
        pub fn is_open()->bool { let hwnd=HWND.load(Ordering::SeqCst);!hwnd.is_null()&&unsafe{IsWindow(hwnd)!=0} }
        pub fn poll()->bool { if !is_open(){return false;}let mut msg=Msg{hwnd:std::ptr::null_mut(),message:0,wparam:0,lparam:0,time:0,point:[0,0],private:0};while unsafe{PeekMessageW(&mut msg,std::ptr::null_mut(),0,0,1)}!=0 { if msg.message==0x0012 {HWND.store(std::ptr::null_mut(),Ordering::SeqCst);return false;}unsafe{TranslateMessage(&msg);DispatchMessageW(&msg);} }is_open() }
        pub fn close()->bool { let hwnd=HWND.swap(std::ptr::null_mut(),Ordering::SeqCst);!hwnd.is_null()&&unsafe{DestroyWindow(hwnd)!=0} }
        pub fn set_title(title:&str)->bool {let hwnd=HWND.load(Ordering::SeqCst);if hwnd.is_null(){return false;}let title=wide(title);unsafe{SetWindowTextW(hwnd,title.as_ptr())!=0}}
        pub fn clear(r:i64,g:i64,b:i64)->bool {let hwnd=HWND.load(Ordering::SeqCst);if hwnd.is_null(){return false;}let dc=unsafe{GetDC(hwnd)};if dc.is_null(){return false;}let mut rect=Rect{left:0,top:0,right:0,bottom:0};let ok=unsafe{GetClientRect(hwnd,&mut rect)!=0};let brush=unsafe{CreateSolidBrush(color(r,g,b))};let drawn=ok&&!brush.is_null()&&unsafe{FillRect(dc,&rect,brush)!=0};if !brush.is_null(){unsafe{DeleteObject(brush);}}unsafe{ReleaseDC(hwnd,dc);}drawn}
        pub fn rect(x:i64,y:i64,w:i64,h:i64,r:i64,g:i64,b:i64,filled:bool)->bool {let hwnd=HWND.load(Ordering::SeqCst);if hwnd.is_null()||w<=0||h<=0{return false;}let dc=unsafe{GetDC(hwnd)};if dc.is_null(){return false;}let shape=Rect{left:x.clamp(-32768,32768) as i32,top:y.clamp(-32768,32768) as i32,right:(x+w).clamp(-32768,32768) as i32,bottom:(y+h).clamp(-32768,32768) as i32};let brush=unsafe{CreateSolidBrush(color(r,g,b))};let drawn=if !brush.is_null(){if filled{unsafe{FillRect(dc,&shape,brush)!=0}}else{unsafe{FrameRect(dc,&shape,brush)!=0}}}else{false};if !brush.is_null(){unsafe{DeleteObject(brush);}}unsafe{ReleaseDC(hwnd,dc);}drawn}
        pub fn line(x1:i64,y1:i64,x2:i64,y2:i64,r:i64,g:i64,b:i64)->bool {let hwnd=HWND.load(Ordering::SeqCst);if hwnd.is_null(){return false;}let dc=unsafe{GetDC(hwnd)};if dc.is_null(){return false;}let pen=unsafe{CreatePen(0,1,color(r,g,b))};let old=if !pen.is_null(){unsafe{SelectObject(dc,pen)}}else{std::ptr::null_mut()};let ok=!pen.is_null()&&unsafe{MoveToEx(dc,x1 as i32,y1 as i32,std::ptr::null_mut())!=0&&LineTo(dc,x2 as i32,y2 as i32)!=0};if !old.is_null(){unsafe{SelectObject(dc,old);DeleteObject(pen);}}unsafe{ReleaseDC(hwnd,dc);}ok}
        pub fn text(x:i64,y:i64,value:&str,r:i64,g:i64,b:i64)->bool {let hwnd=HWND.load(Ordering::SeqCst);if hwnd.is_null(){return false;}let dc=unsafe{GetDC(hwnd)};if dc.is_null(){return false;}let chars:Vec<u16>=value.encode_utf16().collect();unsafe{SetBkMode(dc,1);SetTextColor(dc,color(r,g,b));}let ok=unsafe{TextOutW(dc,x as i32,y as i32,chars.as_ptr(),chars.len().min(i32::MAX as usize) as i32)!=0};unsafe{ReleaseDC(hwnd,dc);}ok}
    }
    #[cfg(windows)] pub fn window_open(title:&str,width:i64,height:i64)->bool {native_window::open(title,width,height)}
    #[cfg(not(windows))] pub fn window_open(_title:&str,_width:i64,_height:i64)->bool {false}
    #[cfg(windows)] pub fn window_poll()->bool {native_window::poll()}
    #[cfg(not(windows))] pub fn window_poll()->bool {false}
    #[cfg(windows)] pub fn window_is_open()->bool {native_window::is_open()}
    #[cfg(not(windows))] pub fn window_is_open()->bool {false}
    #[cfg(windows)] pub fn window_close()->bool {native_window::close()}
    #[cfg(not(windows))] pub fn window_close()->bool {false}
    #[cfg(windows)] pub fn window_set_title(title:&str)->bool {native_window::set_title(title)}
    #[cfg(not(windows))] pub fn window_set_title(_title:&str)->bool {false}
    #[cfg(windows)] pub fn graphics_clear(r:i64,g:i64,b:i64)->bool {native_window::clear(r,g,b)}
    #[cfg(not(windows))] pub fn graphics_clear(_r:i64,_g:i64,_b:i64)->bool {false}
    #[cfg(windows)] pub fn graphics_rect(x:i64,y:i64,w:i64,h:i64,r:i64,g:i64,b:i64,filled:bool)->bool {native_window::rect(x,y,w,h,r,g,b,filled)}
    #[cfg(not(windows))] pub fn graphics_rect(_x:i64,_y:i64,_w:i64,_h:i64,_r:i64,_g:i64,_b:i64,_filled:bool)->bool {false}
    #[cfg(windows)] pub fn graphics_line(x1:i64,y1:i64,x2:i64,y2:i64,r:i64,g:i64,b:i64)->bool {native_window::line(x1,y1,x2,y2,r,g,b)}
    #[cfg(not(windows))] pub fn graphics_line(_x1:i64,_y1:i64,_x2:i64,_y2:i64,_r:i64,_g:i64,_b:i64)->bool {false}
    #[cfg(windows)] pub fn graphics_text(x:i64,y:i64,value:&str,r:i64,g:i64,b:i64)->bool {native_window::text(x,y,value,r,g,b)}
    #[cfg(not(windows))] pub fn graphics_text(_x:i64,_y:i64,_value:&str,_r:i64,_g:i64,_b:i64)->bool {false}
}
"#;

#[derive(Clone, Debug)]
pub struct ImportedModule {
    pub namespace: String,
    pub program: Program,
}

pub fn emit_rust(p: &Program) -> Result<String, Error> {
    emit_rust_with_modules(p, &[])
}

pub fn emit_rust_with_modules(p: &Program, modules: &[ImportedModule]) -> Result<String, Error> {
    let mut out = String::from("#![allow(unused_mut, unused_imports, unused_parens)]\n");
    if !modules.is_empty() {
        out.push_str(WW_HOST);
    }
    let has_defer = p.statements.iter().any(contains_defer)
        || modules
            .iter()
            .any(|m| m.program.statements.iter().any(contains_defer));
    let has_try = p.statements.iter().any(contains_try)
        || modules
            .iter()
            .any(|m| m.program.statements.iter().any(contains_try));
    let has_async = p.statements.iter().any(contains_async)
        || modules
            .iter()
            .any(|m| m.program.statements.iter().any(contains_async));
    if has_async {
        out.push_str(WW_BLOCK_ON);
    }
    if has_defer {
        out.push_str("struct WwDefer<F: FnOnce()>(Option<F>);\nimpl<F: FnOnce()> Drop for WwDefer<F> { fn drop(&mut self) { if let Some(f) = self.0.take() { f(); } } }\n");
    }
    if has_try {
        out.push_str("fn ww_error_text(e: Box<dyn std::any::Any + Send>) -> String { if let Some(s) = e.downcast_ref::<String>() { s.clone() } else if let Some(s) = e.downcast_ref::<&str>() { (*s).to_string() } else { \"unknown WW error\".to_string() } }\n");
    }
    let mut namespaces = modules
        .iter()
        .map(|m| m.namespace.as_str())
        .collect::<std::collections::HashSet<_>>();
    namespaces.insert("__ww_host");
    for module in modules {
        out.push_str(&format!(
            "#[allow(dead_code)] mod {} {{\nuse super::__ww_host;\n",
            rust_ident(&module.namespace)
        ));
        for item in &module.program.statements {
            match item {
                Stmt::Function {
                    name,
                    params,
                    body,
                    is_async,
                } => {
                    let return_type = find_return_type(body, params)
                        .map(|ty| format!(" -> {ty}"))
                        .unwrap_or_default();
                    out.push_str(&format!(
                        "pub {}fn {}({}){return_type} {{\n",
                        if *is_async { "async " } else { "" },
                        rust_ident(name),
                        params
                            .iter()
                            .map(|p| rust_param(p))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                    for stmt in body {
                        emit_stmt(stmt, &mut out, 1, &namespaces)?;
                    }
                    out.push_str("}\n");
                }
                Stmt::Enum { name, variants } => {
                    out.push_str(&format!("pub enum {name} {{ {} }}\n", variants.join(", ")))
                }
                Stmt::TypeAlias { name, target } => {
                    out.push_str(&format!("pub type {name} = {};\n", rust_type(target)))
                }
                Stmt::Import { module, .. } => {
                    return Err(fail(&format!(
                        "nested import '{module}' in modules is not supported yet"
                    )))
                }
                _ => {
                    return Err(fail(&format!(
                        "module '{}' can contain only functions, enums, and type aliases",
                        module.namespace
                    )))
                }
            }
        }
        out.push_str("}\n");
    }
    for s in &p.statements {
        if let Stmt::Object {
            name,
            fields,
            methods,
        } = s
        {
            out.push_str(&format!(
                "pub struct {name} {{ {} }}\n",
                fields
                    .iter()
                    .map(|(field, value)| format!(
                        "pub {}: {}",
                        rust_ident(field),
                        infer_type(value).unwrap_or("i64")
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            out.push_str(&format!(
                "impl {name} {{\npub fn new() -> Self {{ Self {{ {} }} }}\n",
                fields
                    .iter()
                    .map(|(field, value)| Ok(format!(
                        "{}: {}",
                        rust_ident(field),
                        emit_expr(value, &std::collections::HashSet::new())?
                    )))
                    .collect::<Result<Vec<_>, Error>>()?
                    .join(", ")
            ));
            for method in methods {
                let receiver = if method.is_static { "" } else { "&mut self" };
                let params = method
                    .params
                    .iter()
                    .map(|p| rust_param(p))
                    .collect::<Vec<_>>();
                let signature = if receiver.is_empty() {
                    params.join(", ")
                } else {
                    std::iter::once(receiver.to_string())
                        .chain(params)
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let field_names = if method.is_static {
                    std::collections::HashSet::new()
                } else {
                    fields
                        .iter()
                        .map(|(field, _)| field.as_str())
                        .filter(|field| !method.params.iter().any(|p| p == field))
                        .collect::<std::collections::HashSet<_>>()
                };
                let return_type = find_return_type(&method.body, &method.params)
                    .map(|ty| format!(" -> {ty}"))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "pub fn {}({signature}){return_type} {{\n",
                    rust_ident(&method.name)
                ));
                for statement in &method.body {
                    let rewritten = rewrite_fields(statement, &field_names);
                    emit_stmt(&rewritten, &mut out, 1, &namespaces)?;
                }
                out.push_str("}\n");
            }
            out.push_str("}\n");
            out.push_str(&format!(
                "#[allow(non_snake_case)] fn {name}() -> {name} {{ {name}::new() }}\n"
            ));
        }
        if let Stmt::Function {
            name,
            params,
            body,
            is_async,
        } = s
        {
            let return_type = find_return_type(body, params);
            out.push_str(&format!(
                "{}fn {}({}){} {{\n",
                if *is_async { "async " } else { "" },
                rust_ident(name),
                params
                    .iter()
                    .map(|p| rust_param(p))
                    .collect::<Vec<_>>()
                    .join(", "),
                return_type
                    .map(|ty| format!(" -> {ty}"))
                    .unwrap_or_default()
            ));
            for x in body {
                emit_stmt(x, &mut out, 1, &namespaces)?;
            }
            out.push_str("}\n");
        }
        if let Stmt::Enum { name, variants } = s {
            out.push_str(&format!("enum {name} {{ {} }}\n", variants.join(", ")));
        }
        if let Stmt::TypeAlias { name, target } = s {
            out.push_str(&format!("type {name} = {};\n", rust_type(target)));
        }
    }
    out.push_str("fn main() {\n");
    if has_try {
        out.push_str("    std::panic::set_hook(Box::new(|_| {}));\n");
    }
    if has_async {
        out.push_str("    ww_block_on(async {\n");
    }
    for s in &p.statements {
        emit_stmt(s, &mut out, if has_async { 2 } else { 1 }, &namespaces)?;
    }
    if has_async {
        out.push_str("    });\n");
    }
    out.push_str("}\n");
    Ok(out)
}

fn contains_defer(stmt: &Stmt) -> bool {
    contains_kind(stmt, true)
}
fn contains_async(stmt: &Stmt) -> bool {
    match stmt {
        Stmt::Function { is_async, .. } => *is_async,
        Stmt::If { yes, no, .. } => yes.iter().chain(no).any(contains_async),
        Stmt::While { body, .. } | Stmt::Repeat { body, .. } | Stmt::ForRange { body, .. } => {
            body.iter().any(contains_async)
        }
        Stmt::TryCatch { body, handler, .. } => body.iter().chain(handler).any(contains_async),
        Stmt::Switch { cases, default, .. } => cases
            .iter()
            .flat_map(|(_, b)| b)
            .chain(default)
            .any(contains_async),
        Stmt::Object { methods, .. } => methods.iter().flat_map(|m| &m.body).any(contains_async),
        _ => false,
    }
}
fn contains_try(stmt: &Stmt) -> bool {
    contains_kind(stmt, false)
}
fn contains_kind(stmt: &Stmt, defer: bool) -> bool {
    match stmt {
        Stmt::Defer { .. } => defer,
        Stmt::TryCatch { body, handler, .. } => {
            !defer || body.iter().chain(handler).any(|s| contains_kind(s, defer))
        }
        Stmt::If { yes, no, .. } => yes.iter().chain(no).any(|s| contains_kind(s, defer)),
        Stmt::While { body, .. } | Stmt::Repeat { body, .. } | Stmt::ForRange { body, .. } => {
            body.iter().any(|s| contains_kind(s, defer))
        }
        Stmt::Switch { cases, default, .. } => cases
            .iter()
            .flat_map(|(_, b)| b)
            .chain(default)
            .any(|s| contains_kind(s, defer)),
        Stmt::Function { body, .. } => body.iter().any(|s| contains_kind(s, defer)),
        Stmt::Object { methods, .. } => methods
            .iter()
            .flat_map(|m| &m.body)
            .any(|s| contains_kind(s, defer)),
        _ => false,
    }
}
fn rewrite_fields(stmt: &Stmt, fields: &std::collections::HashSet<&str>) -> Stmt {
    fn expr(value: &Expr, fields: &std::collections::HashSet<&str>) -> Expr {
        match value {
            Expr::Name(name) if fields.contains(name.as_str()) => Expr::Member {
                object: Box::new(Expr::Name("self".into())),
                name: name.clone(),
            },
            Expr::Unary { op, value } => Expr::Unary {
                op: op.clone(),
                value: Box::new(expr(value, fields)),
            },
            Expr::Binary { left, op, right } => Expr::Binary {
                left: Box::new(expr(left, fields)),
                op: op.clone(),
                right: Box::new(expr(right, fields)),
            },
            Expr::Call { callee, args } => Expr::Call {
                callee: Box::new(expr(callee, fields)),
                args: args.iter().map(|e| expr(e, fields)).collect(),
            },
            Expr::Member { object, name } => Expr::Member {
                object: Box::new(expr(object, fields)),
                name: name.clone(),
            },
            Expr::Array(items) => Expr::Array(items.iter().map(|e| expr(e, fields)).collect()),
            Expr::Index { object, index } => Expr::Index {
                object: Box::new(expr(object, fields)),
                index: Box::new(expr(index, fields)),
            },
            other => other.clone(),
        }
    }
    match stmt {
        Stmt::Local {
            name,
            value,
            constant,
            span,
        } => Stmt::Local {
            name: name.clone(),
            value: expr(value, fields),
            constant: *constant,
            span: span.clone(),
        },
        Stmt::Expr(value) => Stmt::Expr(expr(value, fields)),
        Stmt::Assign { target, op, value } => Stmt::Assign {
            target: expr(target, fields),
            op: op.clone(),
            value: expr(value, fields),
        },
        Stmt::If { condition, yes, no } => Stmt::If {
            condition: expr(condition, fields),
            yes: yes.iter().map(|s| rewrite_fields(s, fields)).collect(),
            no: no.iter().map(|s| rewrite_fields(s, fields)).collect(),
        },
        Stmt::While { condition, body } => Stmt::While {
            condition: expr(condition, fields),
            body: body.iter().map(|s| rewrite_fields(s, fields)).collect(),
        },
        Stmt::Repeat { body, condition } => Stmt::Repeat {
            body: body.iter().map(|s| rewrite_fields(s, fields)).collect(),
            condition: expr(condition, fields),
        },
        Stmt::ForRange {
            name,
            start,
            end,
            body,
        } => Stmt::ForRange {
            name: name.clone(),
            start: expr(start, fields),
            end: expr(end, fields),
            body: body.iter().map(|s| rewrite_fields(s, fields)).collect(),
        },
        Stmt::Return(value) => Stmt::Return(value.as_ref().map(|e| expr(e, fields))),
        Stmt::Switch {
            value,
            cases,
            default,
        } => Stmt::Switch {
            value: expr(value, fields),
            cases: cases
                .iter()
                .map(|(key, body)| {
                    (
                        expr(key, fields),
                        body.iter().map(|s| rewrite_fields(s, fields)).collect(),
                    )
                })
                .collect(),
            default: default.iter().map(|s| rewrite_fields(s, fields)).collect(),
        },
        other => other.clone(),
    }
}
fn fail(m: &str) -> Error {
    Error {
        message: m.into(),
        span: Span {
            start: 0,
            end: 0,
            line: 1,
            column: 1,
        },
    }
}
fn emit_stmt(
    s: &Stmt,
    o: &mut String,
    d: usize,
    namespaces: &std::collections::HashSet<&str>,
) -> Result<(), Error> {
    let pad = "    ".repeat(d);
    match s {
        Stmt::Import { .. } => {}
        Stmt::Enum { .. } | Stmt::TypeAlias { .. } | Stmt::Object { .. } => {}
        Stmt::UnsupportedSyntax { feature } => {
            return Err(fail(&format!(
                "{feature} are parsed but not supported by the native backend yet"
            )))
        }
        Stmt::Throw(value) => o.push_str(&format!(
            "{pad}panic!(\"{{}}\", {});\n",
            emit_expr(value, namespaces)?
        )),
        Stmt::Defer { value, id } => o.push_str(&format!(
            "{pad}let _ww_defer_{id} = WwDefer(Some(|| {{ {} ; }}));\n",
            emit_expr(value, namespaces)?
        )),
        Stmt::TryCatch {
            body,
            name,
            handler,
        } => {
            o.push_str(&format!(
                "{pad}match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n"
            ));
            for stmt in body {
                emit_stmt(stmt, o, d + 2, namespaces)?;
            }
            o.push_str(&format!("{pad}}})) {{\n{}Ok(_) => {{}},\n{}Err(_ww_error) => {{\n{}let {} = ww_error_text(_ww_error);\n", "    ".repeat(d + 1), "    ".repeat(d + 1), "    ".repeat(d + 2), rust_ident(name)));
            for stmt in handler {
                emit_stmt(stmt, o, d + 2, namespaces)?;
            }
            o.push_str(&format!("{}}}\n{pad}}}\n", "    ".repeat(d + 1)));
        }
        Stmt::Local {
            name,
            value,
            constant,
            ..
        } => o.push_str(&format!(
            "{pad}let {}{} = {};\n",
            if *constant { "" } else { "mut " },
            rust_ident(name),
            emit_expr(value, namespaces)?
        )),
        Stmt::Expr(e) => o.push_str(&format!("{pad}{};\n", emit_expr(e, namespaces)?)),
        Stmt::Assign { target, op, value } => o.push_str(&format!(
            "{pad}{} {op} {};\n",
            emit_expr(target, namespaces)?,
            emit_expr(value, namespaces)?
        )),
        Stmt::If { condition, yes, no } => {
            o.push_str(&format!(
                "{pad}if {} {{\n",
                emit_expr(condition, namespaces)?
            ));
            for x in yes {
                emit_stmt(x, o, d + 1, namespaces)?;
            }
            o.push_str(&format!("{pad}}}"));
            if !no.is_empty() {
                o.push_str(" else {\n");
                for x in no {
                    emit_stmt(x, o, d + 1, namespaces)?;
                }
                o.push_str(&format!("{pad}}}"));
            }
            o.push('\n');
        }
        Stmt::While { condition, body } => {
            o.push_str(&format!(
                "{pad}while {} {{\n",
                emit_expr(condition, namespaces)?
            ));
            for x in body {
                emit_stmt(x, o, d + 1, namespaces)?;
            }
            o.push_str(&format!("{pad}}}\n"));
        }
        Stmt::Repeat { body, condition } => {
            o.push_str(&format!("{pad}loop {{\n"));
            for x in body {
                emit_stmt(x, o, d + 1, namespaces)?;
            }
            o.push_str(&format!(
                "{}if {} {{ break; }}\n{pad}}}\n",
                "    ".repeat(d + 1),
                emit_expr(condition, namespaces)?
            ));
        }
        Stmt::ForRange {
            name,
            start,
            end,
            body,
        } => {
            o.push_str(&format!(
                "{pad}for {name} in {}..{} {{\n",
                emit_expr(start, namespaces)?,
                emit_expr(end, namespaces)?
            ));
            for x in body {
                emit_stmt(x, o, d + 1, namespaces)?;
            }
            o.push_str(&format!("{pad}}}\n"));
        }
        Stmt::Break => o.push_str(&format!("{pad}break;\n")),
        Stmt::Continue => o.push_str(&format!("{pad}continue;\n")),
        Stmt::Switch {
            value,
            cases,
            default,
        } => {
            o.push_str(&format!(
                "{pad}match {} {{\n",
                emit_expr(value, namespaces)?
            ));
            for (key, body) in cases {
                o.push_str(&format!(
                    "{}{key_expr} => {{\n",
                    "    ".repeat(d + 1),
                    key_expr = emit_expr(key, namespaces)?
                ));
                for item in body {
                    if !matches!(item, Stmt::Break) {
                        emit_stmt(item, o, d + 2, namespaces)?;
                    }
                }
                o.push_str(&format!("{}{}}},\n", "    ".repeat(d + 1), ""));
            }
            o.push_str(&format!("{} _ => {{\n", "    ".repeat(d + 1)));
            for item in default {
                if !matches!(item, Stmt::Break) {
                    emit_stmt(item, o, d + 2, namespaces)?;
                }
            }
            o.push_str(&format!("{}}}\n{pad}}}\n", "    ".repeat(d + 1)));
        }
        Stmt::Return(x) => o.push_str(&format!(
            "{pad}return{};\n",
            x.as_ref()
                .map(|e| format!(" {}", emit_expr(e, namespaces).unwrap_or_default()))
                .unwrap_or_default()
        )),
        Stmt::Function { .. } => {}
    }
    Ok(())
}
fn emit_expr(e: &Expr, namespaces: &std::collections::HashSet<&str>) -> Result<String, Error> {
    Ok(match e {
        Expr::Number(n) => n.clone(),
        Expr::String(s) => format!("{:?}", s),
        Expr::Bool(b) => b.to_string(),
        Expr::Nil => "()".into(),
        Expr::Name(n) => rust_ident(n),
        Expr::Unary { op, value } if op == "await" => {
            format!("({}).await", emit_expr(value, namespaces)?)
        }
        Expr::Unary { op, value } => format!(
            "({}{})",
            if op == "not" { "!" } else { op },
            emit_expr(value, namespaces)?
        ),
        Expr::Binary { left, op, right } => {
            if op == "in" || op == "notin" {
                let contains = format!(
                    "{}.contains(&{})",
                    emit_expr(right, namespaces)?,
                    emit_expr(left, namespaces)?
                );
                return Ok(if op == "in" {
                    contains
                } else {
                    format!("!({contains})")
                });
            }
            let op = match op.as_str() {
                "and" => "&&",
                "or" => "||",
                "is" => "==",
                x => x,
            };
            format!(
                "({} {op} {})",
                emit_expr(left, namespaces)?,
                emit_expr(right, namespaces)?
            )
        }
        Expr::Call { callee, args } => {
            let a = args
                .iter()
                .map(|arg| emit_expr(arg, namespaces))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ");
            if let Expr::Member { object, name } = &**callee {
                if let Expr::Name(namespace) = &**object {
                    if namespaces.contains(namespace.as_str()) {
                        return Ok(format!("{namespace}::{}({a})", rust_ident(name)));
                    }
                }
            }
            if matches!(&**callee,Expr::Name(n) if n=="print") {
                let placeholders = std::iter::repeat("{}")
                    .take(args.len())
                    .collect::<Vec<_>>()
                    .join(" ");
                format!(
                    "println!({:?}{}{})",
                    placeholders,
                    if a.is_empty() { "" } else { ", " },
                    a
                )
            } else {
                format!("{}({a})", emit_expr(callee, namespaces)?)
            }
        }
        Expr::Member { object, name } => match &**object {
            Expr::Name(n) if n.chars().next().is_some_and(char::is_uppercase) => {
                format!("{}::{}", emit_expr(object, namespaces)?, rust_ident(name))
            }
            _ => format!("{}.{}", emit_expr(object, namespaces)?, rust_ident(name)),
        },
        Expr::Array(items) => format!(
            "vec![{}]",
            items
                .iter()
                .map(|item| emit_expr(item, namespaces))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        ),
        Expr::Index { object, index } => {
            format!(
                "{}[{} as usize]",
                emit_expr(object, namespaces)?,
                emit_expr(index, namespaces)?
            )
        }
    })
}

fn rust_type(source: &str) -> &str {
    match source {
        "int" => "i64",
        "float" => "f64",
        "bool" => "bool",
        "string" => "String",
        other => other,
    }
}

fn rust_param(param: &str) -> String {
    let (name, ty) = param.split_once(':').unwrap_or((param, "int"));
    let ty = match ty {
        "int" => "i64",
        "float" => "f64",
        "bool" => "bool",
        "string" => "&str",
        other => other,
    };
    format!("{}: {ty}", rust_ident(name))
}

fn infer_type(expr: &Expr) -> Option<&'static str> {
    match expr {
        Expr::Number(n) if n.contains('.') => Some("f64"),
        Expr::Number(_) => Some("i64"),
        Expr::String(_) => Some("String"),
        Expr::Bool(_) => Some("bool"),
        Expr::Name(_) => Some("i64"),
        Expr::Unary { op, .. } if op == "not" => Some("bool"),
        Expr::Unary { value, .. } => infer_type(value),
        Expr::Binary { left, op, right } => {
            if matches!(
                op.as_str(),
                "==" | "!=" | "<" | "<=" | ">" | ">=" | "and" | "or" | "is" | "notin"
            ) {
                Some("bool")
            } else {
                infer_type(left)
                    .or_else(|| infer_type(right))
                    .or(Some("i64"))
            }
        }
        Expr::Call { callee, .. } => match &**callee {
            Expr::Member { object, name } if matches!(&**object, Expr::Name(n) if n == "__ww_host") => {
                match name.as_str() {
                    "file_exists"
                    | "file_write_text"
                    | "file_append_text"
                    | "file_remove"
                    | "file_copy"
                    | "file_rename"
                    | "file_remove_dir"
                    | "file_create_dir"
                    | "gui_message_box"
                    | "gui_confirm"
                    | "audio_beep"
                    | "audio_play_wav"
                    | "audio_stop"
                    | "input_key_down"
                    | "network_tcp_connect" => Some("bool"),
                    "window_open" | "window_poll" | "window_is_open" | "window_close"
                    | "window_set_title" | "graphics_clear" | "graphics_rect" | "graphics_line"
                    | "graphics_text" => Some("bool"),
                    "file_read_text" | "os_cwd" | "os_env" | "os_arg" | "os_platform"
                    | "network_get_text" | "string_copy" => Some("String"),
                    "time_now_ms" => Some("i64"),
                    _ => None,
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn find_return_type(body: &[Stmt], params: &[String]) -> Option<&'static str> {
    let parameter_types = params
        .iter()
        .filter_map(|param| param.split_once(':'))
        .collect::<std::collections::HashMap<_, _>>();
    for stmt in body {
        let found = match stmt {
            Stmt::Return(Some(Expr::Name(name))) => parameter_types
                .get(name.as_str())
                .map(|ty| match *ty {
                    "string" => "String",
                    "float" => "f64",
                    "bool" => "bool",
                    _ => "i64",
                })
                .or(Some("i64")),
            Stmt::Return(Some(value)) => infer_type(value),
            Stmt::If { yes, no, .. } => {
                find_return_type(yes, params).or_else(|| find_return_type(no, params))
            }
            Stmt::While { body, .. } | Stmt::Repeat { body, .. } | Stmt::ForRange { body, .. } => {
                find_return_type(body, params)
            }
            Stmt::TryCatch { body, handler, .. } => {
                find_return_type(body, params).or_else(|| find_return_type(handler, params))
            }
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

fn rust_ident(name: &str) -> String {
    match name {
        "move" | "loop" | "match" | "fn" | "mod" | "pub" | "struct" | "enum" | "impl" | "where"
        | "use" | "crate" | "super" | "dyn" | "ref" | "mut" | "const" | "static" | "unsafe"
        | "extern" | "return" | "if" | "else" | "for" | "while" | "break" | "continue" | "in"
        | "as" | "let" => format!("r#{name}"),
        _ => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn emits_native_function_and_loop() {
        let program = crate::parser::parse(
            &crate::lexer::lex(
                "funct twice(x) { return x * 2; } local n = twice(3); while (n < 7) { n += 1; }",
            )
            .unwrap(),
        )
        .unwrap();
        let generated = emit_rust(&program).unwrap();
        assert!(generated.contains("fn twice(x: i64)"));
        assert!(generated.contains("while (n < 7)"));
    }
    #[test]
    fn emits_object_methods_try_defer_and_async_executor() {
        let program = crate::parser::parse(&crate::lexer::lex("obj P { local x = 1; funct move() { x += 1; } }; async funct value() { return 2; } defer print(1); try { throw \"x\"; } catch (err) { print(err); } local p = P(); p.move(); local n = await value();").unwrap()).unwrap();
        let code = emit_rust(&program).unwrap();
        assert!(code.contains("pub struct P"));
        assert!(code.contains("r#move"));
        assert!(code.contains("catch_unwind"));
        assert!(code.contains("WwDefer"));
        assert!(code.contains("ww_block_on"));
    }
    #[test]
    fn emits_namespaced_imports() {
        let main = crate::parser::parse(
            &crate::lexer::lex(
                "import math; import file as fs; print(math.square(3)); fs.exists(\"x\");",
            )
            .unwrap(),
        )
        .unwrap();
        let module = ImportedModule {
            namespace: "math".into(),
            program: crate::parser::parse(
                &crate::lexer::lex("funct square(x) { return x * x; }").unwrap(),
            )
            .unwrap(),
        };
        let code = emit_rust_with_modules(&main, &[module]).unwrap();
        assert!(code.contains("math::square(3)"));
    }
}
