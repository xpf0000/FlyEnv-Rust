// AppKit rendering parity with the isolated original Capturer Vue fixture.
#import "../../crates/modules/tools/src/capturer/Editor.m"

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc != 2) return 1;
        [NSApplication sharedApplication];
        NSApp.appearance=[NSAppearance appearanceNamed:NSAppearanceNameAqua];
        NSRect frame=NSMakeRect(0,0,800,600);
        NSWindow *window=[[NSWindow alloc] initWithContentRect:frame styleMask:NSWindowStyleMaskBorderless
            backing:NSBackingStoreBuffered defer:NO];
        NSImage *image=[NSImage imageWithSize:frame.size flipped:NO drawingHandler:^BOOL(NSRect bounds) {
            [[NSColor colorWithSRGBRed:216/255.0 green:230/255.0 blue:239/255.0 alpha:1] setFill];
            NSRectFill(bounds);
            return YES;
        }];
        FlyCaptureView *view=[[FlyCaptureView alloc] initWithScreen:image windows:@[] fetch:nil finish:nil chinese:NO];
        window.contentView=view;
        [view setValue:[NSValue valueWithRect:NSMakeRect(140,100,520,300)] forKey:@"rect"];
        [view setValue:@YES forKey:@"selected"];
        [view toolbar];
        [[view viewWithTag:Box] performClick:nil];
        assert(view.subviews.count==20);
        [window display];
        NSBitmapImageRep *rep=[view bitmapImageRepForCachingDisplayInRect:frame];
        [view cacheDisplayInRect:frame toBitmapImageRep:rep];
        assert(rep.pixelsWide==1600);
        return ![[rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}]
            writeToFile:[NSString stringWithUTF8String:argv[1]] atomically:YES];
    }
}
