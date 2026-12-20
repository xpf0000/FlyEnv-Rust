// Compile with Host.m and Editor.m included. Does not request screen access.
#import "../../crates/modules/tools/src/capturer/Host.m"
#import "../../crates/modules/tools/src/capturer/Editor.m"
void FlyCaptureShortcut(void) { abort(); }
void FlyOutput(NSImage *image, BOOL configured, NSDictionary *request) { abort(); }

@interface PointFixture : FlyCaptureView
@property NSPoint point;
@end
@implementation PointFixture
- (NSPoint)point:(NSEvent *)e { return self.point; }
@end

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSArray *chord=@[@"Control",@"Shift",@"F18"];
        perform(@{@"action":@"record"});
        pressed=chord;
        assert([perform(@{@"action":@"record"})[@"key"] isEqual:chord]);
        assert([perform(@{@"action":@"stop"})[@"key"] isEqual:chord]);
        assert(!recorder && !pressed);
        assert(!bindKeys(@[@"Control",@"unsupported"]));
        assert(bindKeys(chord));
        assert(!bindKeys(@[@"unsupported"]) && [boundKeys isEqual:chord]);
        assert(bindKeys(@[]) && !binding);
        assert(bindKeys(chord) && bindKeys(@[]));
        NSImage *screen=[NSImage imageWithSize:NSMakeSize(800,600) flipped:NO drawingHandler:^BOOL(NSRect r) {
            [NSColor.whiteColor setFill];
            NSRectFill(r);
            return YES;
        }];
        NSDictionary *window=@{(id)kCGWindowNumber:@42,(id)kCGWindowLayer:@0,(id)kCGWindowAlpha:@1,
            (id)kCGWindowBounds:CFBridgingRelease(CGRectCreateDictionaryRepresentation(NSMakeRect(30,30,560,400)))};
        PointFixture *view=[[PointFixture alloc] initWithScreen:screen windows:@[window] fetch:^NSImage *(CGWindowID number) {
            assert(number==42);
            return nil;
        } finish:^(NSImage *image,BOOL configured) { abort(); } chinese:NO];
        view.point=NSMakePoint(50,50);
        [view mouseDown:(id)view];
        [view mouseUp:(id)view];
        assert([[view valueForKey:@"windowFailed"] boolValue]);
        assert(![[view valueForKey:@"selected"] boolValue]);
        [view mouseDown:(id)view];
        view.point=NSMakePoint(600,300);
        [view mouseUp:(id)view];
        assert([[view valueForKey:@"selected"] boolValue]);
        assert(![[view valueForKey:@"windowFailed"] boolValue]);
        busy=YES;
        NSUInteger token=generation;
        closeSession();
        if (@available(macOS 14.0,*)) showEditor(@{},token,nil,nil,@[],1);
        assert(!overlay && !busy && !escapeMonitor);
    }
}
