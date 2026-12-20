// clang -fobjc-arc -Wall -Wextra -Werror -framework AppKit -framework QuartzCore \
//   -framework CoreGraphics tests/ui/capturer-editor.m -o /tmp/capturer-editor && /tmp/capturer-editor
// No screen access or windows. Exercise the production gesture state machine,
// undo and renderer with deterministic points and text in place of AppKit input.
#import "../../crates/modules/tools/src/capturer/Editor.m"

@interface EditorFixture : FlyCaptureView
@property NSPoint point;
@property NSInteger actionTag, clickCount;
@property(copy) NSString *string;
@end

@implementation EditorFixture
- (NSInteger)tag { return self.actionTag; }
- (void)toolbar {}
- (NSPoint)point:(NSEvent *)e { return self.point; }
- (void)beginInput { [self setValue:self forKey:@"input"]; }
- (void)choose:(NSInteger)action {
    self.actionTag=action;
    [self press:(id)self];
}
- (void)drag:(NSPoint)a to:(NSPoint)b {
    self.point=a;
    [self mouseDown:(id)self];
    self.point=b;
    [self mouseUp:(id)self];
}
@end

static NSImage *gradient(void) {
    NSBitmapImageRep *rep=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
         pixelsWide:800 pixelsHigh:600 bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES
         isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:32];
    for (int y=0;y<600;y++) for (int x=0;x<800;x++) {
        [rep setColor:[NSColor colorWithDeviceRed:x/800.0 green:y/600.0 blue:0.3 alpha:1] atX:x y:y];
    }
    rep.size=NSMakeSize(400,300);
    NSImage *screen=[[NSImage alloc] initWithSize:rep.size];
    [screen addRepresentation:rep];
    return screen;
}

static NSData *bitmap(NSImage *image) {
    NSBitmapImageRep *rep=(id)image.representations.firstObject;
    return [rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
}

static void assertPaint(NSImage *image, NSInteger x, NSInteger y, NSInteger color) {
    NSBitmapImageRep *rep=(id)image.representations.firstObject;
    NSColor *actual=[[rep colorAtX:x y:y] colorUsingColorSpace:NSColorSpace.sRGBColorSpace];
    NSColor *expected=paint(color);
    assert(actual.alphaComponent==1);
    assert(fabs(actual.redComponent-expected.redComponent)<0.01);
    assert(fabs(actual.greenComponent-expected.greenComponent)<0.01);
    assert(fabs(actual.blueComponent-expected.blueComponent)<0.01);
}

int main(void) {
    @autoreleasepool {
        __block NSImage *output;
        __block BOOL configured;
        EditorFixture *v=[[EditorFixture alloc] initWithScreen:gradient() windows:@[] fetch:nil
            finish:^(NSImage *result,BOOL useConfig) { output=result; configured=useConfig; } chinese:YES];
        NSPoint a=NSMakePoint(50,20), b=NSMakePoint(150,100);
        [v drag:b to:a];
        [v choose:Done];
        assert(configured);
        NSBitmapImageRep *pixels=(id)output.representations.firstObject;
        assert(pixels.pixelsWide==200 && pixels.pixelsHigh==160);
        assert(fabs([pixels colorAtX:0 y:0].greenComponent-40.0/600)<0.03);
        assert(fabs([pixels colorAtX:199 y:159].redComponent-299.0/800)<0.03);
        [v drag:a to:NSMakePoint(300,240)];
        assert(NSEqualRects([[v valueForKey:@"rect"] rectValue],NSMakeRect(150,100,150,140)));
        [v drag:NSMakePoint(200,180) to:NSMakePoint(100,100)];
        assert(NSEqualRects([[v valueForKey:@"rect"] rectValue],NSMakeRect(50,20,150,140)));
        [v choose:SaveAs];
        assert(!configured);
        NSData *original=bitmap(output);
        a=NSMakePoint(90,60);
        b=NSMakePoint(160,120);
        NSArray<FlyMark *> *(^marks)(void)=^{return (NSArray<FlyMark *> *)[v valueForKey:@"marks"];};
        for (Tool i=Box;i<=Tag;i++) {
            [v choose:i];
            v.string=@"测试 Ab";
            if (i==Mosaic) {
                [v drag:a to:NSMakePoint(160,a.y)];
                assert(!marks().count);
                v.point=b;
                [v mouseDown:(id)v];
                v.point=a;
                [v mouseDragged:(id)v];
                assert(!marks().count && [bitmap([v render:2]) isEqual:original]);
                [v mouseUp:(id)v];
                [v choose:Done];
                assertPaint(output,90,100,0);
                assertPaint(output,180,120,0);
                [v choose:33];
                [v drag:NSMakePoint(120,80) to:NSMakePoint(250,200)];
                [v choose:SaveAs];
                assertPaint(output,90,100,0);
                assertPaint(output,180,120,3);
                assertPaint(output,299,279,3);
                [v choose:Undo];
                assertPaint([v render:2],180,120,0);
            } else [v drag:a to:b];
            [v commitInput];
            assert(marks().count==1 && marks().firstObject.tool==i);
            NSData *added=bitmap([v render:2]);
            assert(![added isEqual:original]);
            if (i==Text || i==Tag) {
                v.clickCount=2;
                v.string=@"重新编辑";
                NSPoint t=NSMakePoint(110,62);
                [v drag:t to:t];
                [v commitInput];
                v.clickCount=1;
                assert([marks().firstObject.label isEqual:v.string]);
                [v choose:Undo];
                assert([marks().firstObject.label isEqual:@"测试 Ab"]);
                if (i==Tag) {
                    [v drag:a to:a];
                    assert(marks().firstObject.left);
                    [v choose:Undo];
                }
            } else if (i!=Mosaic) {
                [v drag:NSMakePoint(125,90) to:NSMakePoint(135,100)];
                assert(marks().count==1 && marks().firstObject.a.x==100);
                [v choose:33];
                assert(marks().firstObject.color==3);
                [v choose:22];
                assert(marks().firstObject.weight==2);
                [v choose:Undo];
                [v choose:Undo];
                [v choose:Undo];
            }
            assert([bitmap([v render:2]) isEqual:added]);
            [v choose:Undo];
            if (i==Mosaic) {
                [v choose:41];
                [v drag:a to:b];
                assertPaint([v render:2],150,140,3);
                assert(marks().firstObject.freehand && ![bitmap([v render:2]) isEqual:original]);
                [v choose:Undo];
            }
            assert(!marks().count && [bitmap([v render:2]) isEqual:original]);
        }
        [v choose:Cancel];
        assert(!output && !configured);
        puts("Retina crop, flip, move, seven tools, text edit, tag flip, mask modes, history and export passed");
    }
}
