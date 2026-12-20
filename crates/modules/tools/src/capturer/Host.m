#import "Editor.h"
#import "Output.h"
#import <Carbon/Carbon.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>

extern void FlyCaptureShortcut(void);
@interface FlyScreenPanel : NSPanel
@end
@implementation FlyScreenPanel
- (BOOL)canBecomeKeyWindow { return YES; }
@end

static NSPanel *overlay;
static id escapeMonitor, recorder;
static NSArray *pressed;
static EventHotKeyRef binding;
static NSArray *boundKeys;
static NSUInteger generation;
static BOOL busy;

static void alert(BOOL zh, NSString *message) {
  NSAlert *a = [NSAlert new];
  a.messageText = zh ? @"屏幕截图失败" : @"Screenshot Failed";
  a.informativeText = message;
  [a runModal];
}

static OSStatus trigger(EventHandlerCallRef next, EventRef event,
                        void *context) {
  (void)next;
  (void)context;
  EventHotKeyID identifier;
  if (GetEventParameter(event, kEventParamDirectObject, typeEventHotKeyID, NULL,
                        sizeof(identifier), NULL, &identifier) != noErr ||
      identifier.signature != 'Fcap')
    return eventNotHandledErr;
  if (!busy && !recorder && !NSApp.modalWindow)
    FlyCaptureShortcut();
  return noErr;
}

static NSDictionary *keys(void) {
  static NSDictionary *codes;
  if (!codes) {
    NSMutableDictionary *map = [@{
      @"return" : @36,
      @"enter" : @36,
      @"tab" : @48,
      @" " : @49,
      @"backspace" : @51,
      @"escape" : @53,
      @"arrowleft" : @123,
      @"arrowright" : @124,
      @"arrowdown" : @125,
      @"arrowup" : @126,
      @"delete" : @117,
      @"home" : @115,
      @"end" : @119,
      @"pageup" : @116,
      @"pagedown" : @121
    } mutableCopy];
    NSString *layout = @"asdfhgzxcv bqwerty123465=97-80]ou[ip lj'k;\\,/nm.   `";
    for (NSUInteger i = 0; i < layout.length; i++) {
      NSString *letter = [layout substringWithRange:NSMakeRange(i, 1)];
      if (![letter isEqual:@" "])
        map[letter] = @(i);
    }
    NSArray *function = @[
      @122, @120, @99,  @118, @96,  @97,  @98, @100, @101, @109,
      @103, @111, @105, @107, @113, @106, @64, @79,  @80,  @90
    ];
    for (NSUInteger i = 0; i < function.count; i++)
      map[[NSString stringWithFormat:@"f%lu", i + 1]] = function[i];
    codes = map.copy;
  }
  return codes;
}

static BOOL bindKeys(NSArray *combo) {
  if ([boundKeys isEqual:combo])
    return YES;
  EventHotKeyRef replacement = NULL;
  if (combo.count) {
    UInt32 mods = 0;
    for (NSString *item in combo) {
      if ([item isEqual:@"Meta"])
        mods |= cmdKey;
      if ([item isEqual:@"Control"])
        mods |= controlKey;
      if ([item isEqual:@"Shift"])
        mods |= shiftKey;
      if ([item isEqual:@"Alt"])
        mods |= optionKey;
    }
    NSNumber *code = keys()[[combo.lastObject lowercaseString]];
    if (!code)
      return NO;
    static EventHandlerRef handler;
    EventTypeSpec type = {kEventClassKeyboard, kEventHotKeyPressed};
    if (!handler && InstallApplicationEventHandler(trigger, 1, &type, NULL,
                                                   &handler) != noErr)
      return NO;
    if (RegisterEventHotKey(
            code.unsignedIntValue, mods, (EventHotKeyID){'Fcap', 1},
            GetApplicationEventTarget(), 0, &replacement) != noErr)
      return NO;
  }
  if (binding)
    UnregisterEventHotKey(binding);
  binding = replacement;
  boundKeys = combo;
  return YES;
}

static void stopRecording(void) {
  if (recorder)
    [NSEvent removeMonitor:recorder];
  recorder = nil;
  pressed = nil;
}

static NSArray *record(void) {
  if (!recorder)
    recorder = [NSEvent
        addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown
                                     handler:^NSEvent *(NSEvent *event) {
                                       if (event.keyCode == 48 || event.window != NSApp.mainWindow ||
                                           NSApp.modalWindow || busy)
                                         return event;
                                       NSMutableArray *combo =
                                           [NSMutableArray array];
                                       if (event.modifierFlags &
                                           NSEventModifierFlagCommand)
                                         [combo addObject:@"Meta"];
                                       if (event.modifierFlags &
                                           NSEventModifierFlagShift)
                                         [combo addObject:@"Shift"];
                                       if (event.modifierFlags &
                                           NSEventModifierFlagControl)
                                         [combo addObject:@"Control"];
                                       if (event.modifierFlags &
                                           NSEventModifierFlagOption)
                                         [combo addObject:@"Alt"];
                                       NSString *key =
                                           [keys()
                                               allKeysForObject:@(event
                                                                      .keyCode)]
                                               .firstObject;
                                       if (key) {
                                         [combo addObject:
                                                    (key.length > 1 ||
                                                     (event.modifierFlags &
                                                      NSEventModifierFlagShift))
                                                        ? key.uppercaseString
                                                        : key];
                                         pressed = combo;
                                       }
                                       return nil;
                                     }];
  // Keep the final chord available until leave, even while a poll is in flight.
  return pressed ?: @[];
}

static void closeSession(void) {
  generation++;
  if (escapeMonitor)
    [NSEvent removeMonitor:escapeMonitor];
  escapeMonitor = nil;
  [overlay orderOut:nil];
  overlay.contentView = nil;
  [overlay close];
  overlay = nil;
  busy = NO;
}

// SCScreenshotManager delivers the retained pixels on its own queue.
static NSImage *take(SCContentFilter *filter, NSSize size, CGFloat scale)
    API_AVAILABLE(macos(14.0)) {
  SCStreamConfiguration *config = [SCStreamConfiguration new];
  config.width = round(size.width * scale);
  config.height = round(size.height * scale);
  config.showsCursor = NO;
  config.ignoreShadowsSingleWindow = YES;
  dispatch_semaphore_t done = dispatch_semaphore_create(0);
  __block NSImage *image = nil;
  [SCScreenshotManager
      captureImageWithFilter:filter
               configuration:config
           completionHandler:^(CGImageRef pixels, NSError *error) {
             if (pixels && !error)
               image = [[NSImage alloc] initWithCGImage:pixels size:size];
             dispatch_semaphore_signal(done);
           }];
  if (dispatch_semaphore_wait(
          done, dispatch_time(DISPATCH_TIME_NOW, 2 * NSEC_PER_SEC)))
    return nil;
  return image;
}

static void showEditor(NSDictionary *request, NSUInteger token, NSImage *screen,
                       SCShareableContent *content, NSArray *windows,
                       CGFloat scale) API_AVAILABLE(macos(14.0)) {
  if (token != generation)
    return;
  BOOL zh = [request[@"zh"] boolValue];
  if (!screen) {
    closeSession();
    alert(zh, zh ? @"获取屏幕截图失败, 请重试"
                 : @"Failed to capture screenshot, please try again");
    return;
  }
  NSRect bounds = {NSZeroPoint, screen.size};
  overlay = [[FlyScreenPanel alloc] initWithContentRect:bounds
                                       styleMask:NSWindowStyleMaskBorderless
                                         backing:NSBackingStoreBuffered
                                           defer:NO];
  overlay.releasedWhenClosed = NO;
  overlay.hidesOnDeactivate = NO;
  overlay.level = NSScreenSaverWindowLevel;
  overlay.hasShadow = NO;
  overlay.acceptsMouseMovedEvents = YES;
  overlay.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces |
                               NSWindowCollectionBehaviorFullScreenAuxiliary;
  NSView *view = FlyEditor(
      screen, windows,
      ^NSImage *(CGWindowID number) {
        for (SCWindow *w in content.windows)
          if (w.windowID == number) {
            SCContentFilter *filter =
                [[SCContentFilter alloc] initWithDesktopIndependentWindow:w];
            return take(filter, w.frame.size, scale);
          }
        return nil;
      },
      ^(NSImage *image, BOOL configured) {
        if (generation != token)
          return;
        closeSession();
        if (image)
          FlyOutput(image, configured, request);
      },
      zh);
  overlay.contentView = view;
  [NSApp activateIgnoringOtherApps:YES];
  [overlay makeKeyAndOrderFront:nil];
  [overlay makeFirstResponder:view];
}

static void begin(NSDictionary *request) API_AVAILABLE(macos(14.0)) {
  BOOL zh = [request[@"zh"] boolValue];
  if (busy)
    return;
  if (!CGPreflightScreenCaptureAccess() && !CGRequestScreenCaptureAccess()) {
    alert(zh, zh ? @"请在系统设置的隐私与安全性中允许录屏后重试。"
                 : @"Allow Screen Recording under Privacy & Security in System "
                   @"Settings, then retry.");
    return;
  }
  busy = YES;
  NSUInteger token = ++generation;
  stopRecording();
  escapeMonitor =
      [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown
                                            handler:^NSEvent *(NSEvent *e) {
                                              if (e.keyCode != 53)
                                                return e;
                                              closeSession();
                                              return nil;
                                            }];
  BOOL hide = [request[@"hide"] boolValue] && NSApp.mainWindow.visible;
  if (hide)
    [NSApp.mainWindow orderOut:nil];
  CGFloat scale = NSScreen.screens.firstObject.backingScaleFactor;
  dispatch_after(
      dispatch_time(DISPATCH_TIME_NOW, hide ? 150 * NSEC_PER_MSEC : 0),
      dispatch_get_main_queue(), ^{
        if (generation != token)
          return;
        NSArray *windows = CFBridgingRelease(
            CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly |
                                           kCGWindowListExcludeDesktopElements,
                                       kCGNullWindowID));
        [SCShareableContent
            getShareableContentExcludingDesktopWindows:NO
                                   onScreenWindowsOnly:YES
                                     completionHandler:^(
                                         SCShareableContent *content,
                                         NSError *error) {
                                       if (error) NSLog(@"FlyEnv capture error %ld", (long)error.code);
                                       dispatch_async(
                                           dispatch_get_global_queue(
                                               QOS_CLASS_USER_INITIATED, 0),
                                           ^{
                                             NSImage *screen = nil;
                                             for (SCDisplay *display in content
                                                      .displays)
                                               if (display.displayID ==
                                                   CGMainDisplayID()) {
                                                 SCContentFilter *filter =
                                                     [[SCContentFilter alloc]
                                                          initWithDisplay:
                                                              display
                                                         excludingWindows:@[]];
                                                 for (int attempt = 0;
                                                      !screen && attempt < 3;
                                                      attempt++)
                                                   screen =
                                                       take(filter,
                                                            display.frame.size,
                                                            scale);
                                               }
                                             dispatch_async(
                                                 dispatch_get_main_queue(), ^{
                                                   showEditor(request, token,
                                                              screen, content,
                                                              windows, scale);
                                                 });
                                           });
                                     }];
      });
}

static NSDictionary *perform(NSDictionary *request) {
  NSString *action = request[@"action"];
  BOOL zh = [request[@"zh"] boolValue];
  if ([action isEqual:@"record"])
    return @{@"key" : record()};
  if ([action isEqual:@"stop"]) {
    NSArray *last = pressed ?: @[];
    stopRecording();
    return @{@"key" : last};
  }
  if ([action isEqual:@"bind"] && !bindKeys(request[@"key"]))
    return @{
      @"error" : zh ? @"快捷键无效或已被占用"
                    : @"Shortcut unavailable or already in use"
    };
  if ([action isEqual:@"choose"]) {
    NSOpenPanel *panel = [NSOpenPanel openPanel];
    panel.canChooseFiles = NO;
    panel.canChooseDirectories = YES;
    panel.canCreateDirectories = YES;
    panel.showsHiddenFiles = YES;
    return @{
      @"dir" : [panel runModal] == NSModalResponseOK ? panel.URL.path : @"",
      @"key" : @[]
    };
  }
  if ([action isEqual:@"trial"]) {
    NSAlert *a = [NSAlert new];
    a.messageText =
        zh ? @"当前未获得许可证, 可试用三天"
           : @"Currently without a license, you can try for three days";
    [a addButtonWithTitle:zh ? @"确定" : @"OK"];
    [a addButtonWithTitle:zh ? @"取消" : @"Cancel"];
    return @{@"accept" : [a runModal] == NSAlertFirstButtonReturn ? @YES : @NO};
  }
  if ([action isEqual:@"expired"])
    alert(zh, zh ? @"试用已到期" : @"The trial has expired");
  if ([action isEqual:@"error"])
    alert(zh, request[@"message"]);
  if ([action isEqual:@"start"]) {
    if (@available(macOS 14.0, *))
      begin(request);
    else
      return @{@"error" : @"macOS 14+"};
  }
  return @{@"key" : @[]};
}

char *FlyCapture(const char *input) {
  @autoreleasepool {
    NSDictionary *request = [NSJSONSerialization
        JSONObjectWithData:[NSData dataWithBytes:input length:strlen(input)]
                   options:0
                     error:nil];
    __block NSDictionary *reply;
    void (^run)(void) = ^{
      reply = perform(request);
    };
    if (NSThread.isMainThread)
      run();
    else
      dispatch_sync(dispatch_get_main_queue(), run);
    NSData *data = [NSJSONSerialization dataWithJSONObject:reply
                                                   options:0
                                                     error:nil];
    return strdup([[NSString alloc] initWithData:data
                                        encoding:NSUTF8StringEncoding]
                      .UTF8String);
  }
}
void FlyRelease(char *output) { free(output); }
