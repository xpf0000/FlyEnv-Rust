// AppKit rendering parity with the isolated original Capturer Vue fixture.
#import "../../crates/modules/tools/src/capturer/Editor.m"

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc != 2 && argc != 3) return 1;
        BOOL mask=argc==3;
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
        [[view viewWithTag:mask ? Mosaic : Box] performClick:nil];
        assert(view.subviews.count==(mask ? 22 : 20));
        if (mask) {
            NSButton *button=(id)[view viewWithTag:Mosaic];
            assert(NSEqualSizes(button.image.size,NSMakeSize(16,16)));
            assert(button.image.isTemplate);
            for (NSInteger i=0;i<6;i++) assert([view viewWithTag:30+i]);
            [[view viewWithTag:32] performClick:nil];
            for (NSNumber *kind in @[@(NSEventTypeLeftMouseDown),@(NSEventTypeLeftMouseDragged)]) {
                BOOL down=kind.integerValue==NSEventTypeLeftMouseDown;
                NSPoint point=down ? NSMakePoint(230,440) : NSMakePoint(520,280);
                NSEvent *event=[NSEvent mouseEventWithType:kind.unsignedIntegerValue location:point modifierFlags:0
                    timestamp:0 windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:1 pressure:1];
                if (down) [view mouseDown:event]; else [view mouseDragged:event];
            }
        }
        [window display];
        NSBitmapImageRep *rep=[view bitmapImageRepForCachingDisplayInRect:frame];
        [view cacheDisplayInRect:frame toBitmapImageRep:rep];
        assert(rep.pixelsWide==1600);
        if (![[rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}]
            writeToFile:[NSString stringWithUTF8String:argv[1]] atomically:YES]) return 1;
        if (!mask) return 0;
        assert([rep colorAtX:460 y:400].blueComponent>0.98);
        assert([rep colorAtX:600 y:400].redComponent>0.8);
        [view mouseUp:[NSEvent mouseEventWithType:NSEventTypeLeftMouseUp location:NSMakePoint(520,280)
            modifierFlags:0 timestamp:0 windowNumber:window.windowNumber context:nil eventNumber:0 clickCount:1 pressure:0]];
        [window display];
        [view cacheDisplayInRect:frame toBitmapImageRep:rep];
        assert([rep colorAtX:600 y:400].redComponent<0.5);
        return ![[rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}]
            writeToFile:[NSString stringWithUTF8String:argv[2]] atomically:YES];
    }
}
