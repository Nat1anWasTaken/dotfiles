// osascript -l JavaScript screenshot.js <輸出的 .jpg>
// 拍下最前面視窗所在的螢幕，略過 Hark 自己的輸入框，並印出目前 app 的 JSON。
ObjC.import('AppKit');
ObjC.import('CoreGraphics');
// CGRect 直接宣告成結構時 JXA 傳不過去；在 arm64 上等同四個 double。
ObjC.bindFunction('CGWindowListCreateImage', ['@', ['double', 'double', 'double', 'double', 'uint32', 'uint32', 'uint32']]);
ObjC.bindFunction('CGPreflightScreenCaptureAccess', ['bool', []]);
ObjC.bindFunction('CGRequestScreenCaptureAccess', ['bool', []]);

function run([path]) {
  const app = $.NSWorkspace.sharedWorkspace.frontmostApplication;
  const info = { app: ObjC.unwrap(app.localizedName), window: '', captured: false };
  if (!$.CGPreflightScreenCaptureAccess()) {
    $.CGRequestScreenCaptureAccess();
    info.error = 'Hark has no Screen Recording permission (System Settings > Privacy & Security > Screen & System Audio Recording)';
    return JSON.stringify(info);
  }

  // 由前到後，只含畫面上的視窗。
  const windows = ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo(1 | 16, 0)));
  const front = windows.find(w => w.kCGWindowOwnerPID === app.processIdentifier && w.kCGWindowLayer === 0);
  info.window = front?.kCGWindowName ?? '';

  // CGWindow 的原點在主螢幕左上角，NSScreen 的在左下角。
  const screens = ObjC.unwrap($.NSScreen.screens).map(s => s.frame);
  const top = screens[0].size.height;
  const rects = screens.map(f => ({ x: f.origin.x, y: top - f.origin.y - f.size.height, w: f.size.width, h: f.size.height }));
  const b = front?.kCGWindowBounds;
  const cx = b ? b.X + b.Width / 2 : 0, cy = b ? b.Y + b.Height / 2 : 0;
  const r = rects.find(r => cx >= r.x && cx < r.x + r.w && cy >= r.y && cy < r.y + r.h) ?? rects[0];

  const bars = windows.filter(w => w.kCGWindowOwnerName === 'Hark' && w.kCGWindowLayer > 0 && w.kCGWindowLayer < 20);
  const bar = bars[bars.length - 1];
  // 4：只拍這個視窗以下的；1：拍畫面上全部。
  const image = $.CGWindowListCreateImage(r.x, r.y, r.w, r.h, bar ? 4 : 1, bar ? bar.kCGWindowNumber : 0, 0);
  const rep = $.NSBitmapImageRep.alloc.initWithCGImage(image);
  const jpeg = rep.representationUsingTypeProperties($.NSBitmapImageFileTypeJPEG, $({ NSImageCompressionFactor: 0.8 }));
  info.captured = Boolean(jpeg.writeToFileAtomically(path, true));
  return JSON.stringify(info);
}
