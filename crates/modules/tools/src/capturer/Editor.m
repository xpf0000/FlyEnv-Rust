#import "Editor.h"

typedef NS_ENUM(NSInteger, Tool) {
    None, Box, Oval, Arrow, Pen, Mosaic, Text, Tag, Undo, SaveAs, Cancel, Done
};

static NSRect span(NSPoint a, NSPoint b) {
    return NSMakeRect(MIN(a.x,b.x), MIN(a.y,b.y), fabs(a.x-b.x), fabs(a.y-b.y));
}

static CGFloat clamp(CGFloat x, CGFloat limit) {
    return MAX(0, MIN(x,limit));
}

static NSColor *paint(NSInteger i) {
    const unsigned palette[] = {0xF56C6C,0xE6A23C,0x67C23A,0x409EFF,0x909399,0xFFFFFF};
    unsigned rgb = palette[i];
    return [NSColor colorWithSRGBRed:(rgb>>16)/255.0 green:((rgb>>8)&255)/255.0
                               blue:(rgb&255)/255.0 alpha:1];
}

static void rounded(NSRect r, NSColor *color, CGFloat radius) {
    [color setFill];
    [[NSBezierPath bezierPathWithRoundedRect:r xRadius:radius yRadius:radius] fill];
}

// Original render/svg/masaike.svg in 48-unit coordinates. A template keeps
// the same diagonal tiles in light, dark and selected toolbar states.
static NSImage *maskIcon(NSString *label) {
    NSImage *icon=[NSImage imageWithSize:NSMakeSize(16,16) flipped:YES drawingHandler:^BOOL(NSRect bounds) {
        CGContextRef ctx=NSGraphicsContext.currentContext.CGContext;
        CGContextScaleCTM(ctx,NSWidth(bounds)/48,NSHeight(bounds)/48);
        [NSColor.blackColor setFill];
        CGContextMoveToPoint(ctx,6,38);
        CGContextAddLineToPoint(ctx,6,10);
        CGContextAddQuadCurveToPoint(ctx,6,6,10,6);
        CGContextAddLineToPoint(ctx,38,6);
        CGContextAddQuadCurveToPoint(ctx,42,6,42,10);
        CGContextAddLineToPoint(ctx,42,38);
        CGContextAddQuadCurveToPoint(ctx,42,42,38,42);
        CGContextAddLineToPoint(ctx,10,42);
        CGContextAddQuadCurveToPoint(ctx,6,42,6,38);
        CGContextClosePath(ctx);
        CGContextAddRect(ctx,CGRectMake(10,10,28,28));
        CGContextEOFillPath(ctx);
        rounded(NSMakeRect(12,12,12,12),NSColor.blackColor,1);
        rounded(NSMakeRect(24,24,12,12),NSColor.blackColor,1);
        return YES;
    }];
    icon.template=YES;
    icon.accessibilityDescription=label;
    return icon;
}

// Handles use a 3 x 3 grid, skipping the center. Keep the opposite point
// fixed so dragging through it naturally flips the selection.
static NSPoint handlePoint(NSRect r, NSInteger h) {
    return NSMakePoint(NSMinX(r)+NSWidth(r)*(h%3)/2, NSMinY(r)+NSHeight(r)*(h/3)/2);
}

static NSRect resizeBox(NSRect r, NSInteger h, NSPoint p) {
    NSPoint anchor = handlePoint(r,8-h);
    if (h%3 == 1) { anchor.x = NSMinX(r); p.x = NSMaxX(r); }
    if (h/3 == 1) { anchor.y = NSMinY(r); p.y = NSMaxY(r); }
    return span(anchor,p);
}

static BOOL nearPoint(NSPoint a, NSPoint b) {
    return hypot(a.x-b.x,a.y-b.y) <= 6;
}

static void knob(NSPoint p) {
    NSBezierPath *path = [NSBezierPath bezierPathWithOvalInRect:NSMakeRect(p.x-4,p.y-4,8,8)];
    [NSColor.whiteColor setFill];
    [path fill];
    [paint(3) setStroke];
    [path stroke];
}

static NSInteger boxHandle(NSRect r, NSPoint p, BOOL draw) {
    for (NSInteger i=0;i<9;i++) {
        if (i==4) continue;
        NSPoint q = handlePoint(r,i);
        if (draw) knob(q);
        else if (nearPoint(q,p)) return i;
    }
    return -1;
}

static void placeImage(NSImage *image, NSRect r) {
    [image drawInRect:r fromRect:NSZeroRect operation:NSCompositingOperationSourceOver
             fraction:1 respectFlipped:YES hints:nil];
}

@interface FlyMark : NSObject
@property Tool tool;
@property NSInteger color, weight;
@property BOOL freehand, left;
@property NSPoint a, b;
@property(strong) NSBezierPath *line;
@property(copy) NSString *label;
@end

@implementation FlyMark
- (FlyMark *)duplicate {
    FlyMark *m = [FlyMark new];
    m.tool = _tool; m.color = _color; m.weight = _weight;
    m.freehand = _freehand; m.left = _left;
    m.a = _a; m.b = _b; m.line = [_line copy]; m.label = _label;
    return m;
}

- (CGFloat)width {
    static const CGFloat widths[][3] = {
        {}, {2,5,9}, {2,5,9}, {8,12,16}, {2,6,10}, {12,24,36}, {18,26,32}, {18,26,32}
    };
    return widths[_tool][_weight];
}

- (NSDictionary *)attributes {
    return @{NSFontAttributeName:[NSFont systemFontOfSize:self.width],
             NSForegroundColorAttributeName:(_tool==Tag ? NSColor.whiteColor : paint(_color))};
}

- (NSRect)textRect {
    NSSize size = [_label sizeWithAttributes:self.attributes];
    CGFloat w = ceil(size.width)+12, h = MAX(ceil(size.height),self.width)+10;
    CGFloat x = _a.x;
    if (_tool == Tag) x += _left ? -w-12 : 12;
    return NSMakeRect(x,_a.y-12,w,h);
}

- (NSBezierPath *)arrow {
    CGFloat dx=_b.x-_a.x, dy=_b.y-_a.y, d=hypot(dx,dy);
    CGFloat w=MIN(self.width,d/5), shaft=d-4*w, foot=w/3.5;
    NSBezierPath *path = [NSBezierPath bezierPath];
    [path appendBezierPathWithArcWithCenter:NSMakePoint(foot,0) radius:foot startAngle:90 endAngle:270];
    [path lineToPoint:NSMakePoint(shaft,-w/1.5)];
    [path lineToPoint:NSMakePoint(shaft-foot,-1.5*w-foot)];
    [path lineToPoint:NSMakePoint(d,0)];
    [path lineToPoint:NSMakePoint(shaft-foot,1.5*w+foot)];
    [path lineToPoint:NSMakePoint(shaft,w/1.5)];
    [path closePath];
    NSAffineTransform *t = [NSAffineTransform transform];
    [t translateXBy:_a.x yBy:_a.y];
    [t rotateByRadians:atan2(dy,dx)];
    [path transformUsingAffineTransform:t];
    return path;
}

- (BOOL)contains:(NSPoint)p {
    switch (_tool) {
        case Mosaic: return NO;
        case Arrow: return [self.arrow containsPoint:p];
        case Text: case Tag: return NSPointInRect(p,self.textRect) || nearPoint(p,_a);
        case Pen: {
            NSPoint a=NSZeroPoint, b;
            for (NSInteger i=0; i<_line.elementCount; i++) {
                [_line elementAtIndex:i associatedPoints:&b];
                if (i) {
                    CGFloat x=b.x-a.x, y=b.y-a.y;
                    CGFloat u=clamp(((p.x-a.x)*x+(p.y-a.y)*y)/MAX(1,x*x+y*y),1);
                    if (hypot(p.x-a.x-u*x,p.y-a.y-u*y)<=self.width/2+2) return YES;
                }
                a=b;
            }
            return NO;
        }
        default: return NSPointInRect(p,NSInsetRect(span(_a,_b),-self.width/2,-self.width/2));
    }
}

- (void)drawWithHandles:(BOOL)handles {
    NSRect r = span(_a,_b);
    [paint(_color) set];
    if (_tool==Text || _tool==Tag) {
        r=self.textRect;
        if (_tool==Tag) {
            [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(_a.x-4,_a.y-4,8,8)] fill];
            rounded(r,[NSColor.blackColor colorWithAlphaComponent:0.5],4);
            CGFloat x=_left ? NSMaxX(r) : NSMinX(r);
            NSBezierPath *flag=[NSBezierPath bezierPath];
            [flag moveToPoint:NSMakePoint(x,_a.y-5)];
            [flag lineToPoint:NSMakePoint(x+(_left ? 6 : -6),_a.y)];
            [flag lineToPoint:NSMakePoint(x,_a.y+5)];
            [flag fill];
        }
        [_label drawAtPoint:NSMakePoint(NSMinX(r)+6,NSMinY(r)+5) withAttributes:self.attributes];
        if (handles) { [paint(3) setFill]; NSFrameRect(r); }
    } else if (_tool==Mosaic && !_freehand) {
        NSRectFill(r);
    } else if (_tool==Arrow) {
        if (!NSEqualPoints(_a,_b)) [self.arrow fill];
        if (handles) { knob(_a); knob(_b); }
    } else {
        NSBezierPath *path=_line;
        if (_tool==Box) path=[NSBezierPath bezierPathWithRoundedRect:r xRadius:4 yRadius:4];
        if (_tool==Oval) path=[NSBezierPath bezierPathWithOvalInRect:r];
        path.lineWidth=self.width;
        path.lineCapStyle=NSLineCapStyleRound;
        path.lineJoinStyle=NSLineJoinStyleRound;
        [path stroke];
        if (handles && !_freehand) boxHandle(r,NSZeroPoint,YES);
    }
}
@end

typedef NS_ENUM(NSInteger, Gesture) { Idle, SelectArea, SelectMask, Adjust, Create, Edit };

@interface FlyCaptureView : NSView <NSTextViewDelegate> {
    NSImage *_screen, *_windowImage;
    NSBitmapImageRep *_pixels;
    NSArray<NSDictionary *> *_windows;
    NSImage *(^_fetch)(CGWindowID);
    void (^_finish)(NSImage *,BOOL);
    BOOL _chinese, _selected, _fixed, _hand, _windowFailed;
    NSRect _rect, _original, _bar, _options;
    NSPoint _cursor, _start;
    CGFloat _scale;
    CGWindowID _hover;
    Tool _tool;
    NSInteger _colors[8], _weights[8], _handle;
    Gesture _gesture;
    NSMutableArray<FlyMark *> *_marks;
    NSMutableArray<NSArray<FlyMark *> *> *_history;
    FlyMark *_active, *_before;
    NSTextView *_input;
}
@end

@implementation FlyCaptureView

- (instancetype)initWithScreen:(NSImage *)screen windows:(NSArray *)windows
                         fetch:(NSImage *(^)(CGWindowID))fetch
                        finish:(void (^)(NSImage *,BOOL))finish chinese:(BOOL)chinese {
    if ((self=[super initWithFrame:(NSRect){NSZeroPoint,screen.size}])) {
        _screen=screen;
        _windows=windows;
        _fetch=[fetch copy];
        _finish=[finish copy];
        _chinese=chinese;
        _marks=[NSMutableArray array];
        _history=[NSMutableArray array];
        _pixels=[[NSBitmapImageRep alloc] initWithCGImage:[screen CGImageForProposedRect:NULL context:nil hints:nil]];
        _scale=_pixels.pixelsWide/screen.size.width;
        for (Tool i=Box;i<=Mosaic;i++) _weights[i]=1;
        [self addTrackingArea:[[NSTrackingArea alloc] initWithRect:NSZeroRect
             options:NSTrackingInVisibleRect|NSTrackingMouseMoved|NSTrackingActiveAlways owner:self userInfo:nil]];
        NSPoint mouse=NSEvent.mouseLocation;
        _cursor=NSMakePoint(mouse.x,screen.size.height-mouse.y);
        [self hover];
    }
    return self;
}

- (BOOL)isFlipped { return YES; }
- (BOOL)acceptsFirstResponder { return YES; }
- (BOOL)adjustable { return !_fixed && !_tool && !_marks.count; }

- (void)hover {
    _rect=self.bounds;
    _hover=0;
    for (NSDictionary *w in _windows) {
        CGRect r;
        if ([w[(id)kCGWindowLayer] integerValue] || [w[(id)kCGWindowAlpha] doubleValue]<=0 ||
            !CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)w[(id)kCGWindowBounds],&r) ||
            !NSPointInRect(_cursor,r)) continue;
        _rect=r;
        _hover=[w[(id)kCGWindowNumber] unsignedIntValue];
        break;
    }
}

- (void)drawMagnifier {
    CGFloat x=_cursor.x+16, y=_cursor.y+16;
    if (x+132>NSWidth(self.bounds)) x=_cursor.x-148;
    if (y+146>NSHeight(self.bounds)) y=_cursor.y-162;
    NSInteger px=clamp(round(_cursor.x*_scale),_pixels.pixelsWide-1);
    NSInteger py=clamp(round(_cursor.y*_scale),_pixels.pixelsHigh-1);
    NSColor *c=[[_pixels colorAtX:px y:py] colorUsingColorSpace:NSColorSpace.sRGBColorSpace];
    int r=round(c.redComponent*255),g=round(c.greenComponent*255),b=round(c.blueComponent*255);
    rounded(NSMakeRect(x,y,132,146),NSColor.windowBackgroundColor,6);
    [NSGraphicsContext saveGraphicsState];
    NSRectClip(NSMakeRect(x+6,y+6,120,80));
    NSGraphicsContext.currentContext.imageInterpolation=NSImageInterpolationNone;
    placeImage(_screen,NSMakeRect(x+66-_cursor.x*4,y+46-_cursor.y*4,NSWidth(self.bounds)*4,NSHeight(self.bounds)*4));
    [paint(3) setFill];
    NSRectFill(NSMakeRect(x+66,y+6,1,80));
    NSRectFill(NSMakeRect(x+6,y+46,120,1));
    [NSGraphicsContext restoreGraphicsState];
    NSArray *keys=@[_chinese ? @"坐标":@"Coordinates",@"HEX",@"RGB"];
    NSArray *values=@[[NSString stringWithFormat:@"%.0f, %.0f",floor(_cursor.x),floor(_cursor.y)],
                      [NSString stringWithFormat:@"#%02x%02x%02x",r,g,b],
                      [NSString stringWithFormat:@"%d, %d, %d",r,g,b]];
    NSDictionary *a=@{NSFontAttributeName:[NSFont systemFontOfSize:11],NSForegroundColorAttributeName:NSColor.labelColor};
    for (int i=0;i<3;i++) {
        [keys[i] drawAtPoint:NSMakePoint(x+6,y+90+i*17) withAttributes:a];
        [values[i] drawAtPoint:NSMakePoint(x+126-[values[i] sizeWithAttributes:a].width,y+90+i*17) withAttributes:a];
    }
}

- (void)drawContent:(BOOL)editing {
    [NSGraphicsContext saveGraphicsState];
    NSRectClip(_rect);
    if (_windowImage) placeImage(_windowImage,_rect);
    else placeImage(_screen,self.bounds);
    for (FlyMark *m in _marks) {
        if (_input && m==_active) continue;
        [m drawWithHandles:editing && m==_active];
    }
    if (editing && _gesture==SelectMask) {
        [paint(3) setFill];
        NSFrameRectWithWidth(span(_start,_cursor),2);
    }
    [NSGraphicsContext restoreGraphicsState];
}

- (void)drawRect:(NSRect)dirty {
    placeImage(_screen,self.bounds);
    [[NSColor.blackColor colorWithAlphaComponent:0.4] setFill];
    NSRectFillUsingOperation(self.bounds,NSCompositingOperationSourceOver);
    [self drawContent:YES];
    [paint(3) setFill];
    NSFrameRectWithWidth(_rect,2);
    if (_selected && self.adjustable) boxHandle(_rect,NSZeroPoint,YES);
    NSString *size=[NSString stringWithFormat:@"%.0f × %.0f",NSWidth(_rect),NSHeight(_rect)];
    NSRect chip=NSMakeRect(MAX(6,NSMinX(_rect)),NSMinY(_rect)<31 ? 6:NSMinY(_rect)-31,86,25);
    rounded(chip,NSColor.windowBackgroundColor,4);
    [size drawAtPoint:NSMakePoint(chip.origin.x+8,chip.origin.y+6)
        withAttributes:@{NSFontAttributeName:[NSFont systemFontOfSize:10], NSForegroundColorAttributeName:NSColor.labelColor}];
    if (!_selected || (_gesture==Adjust && _handle>=0)) [self drawMagnifier];
    if (_windowFailed) {
        NSString *message=_chinese?@"未能获取窗口图像，请重新选择或拖动截图":@"Window unavailable. Select again or drag a region.";
        NSRect banner=NSMakeRect((NSWidth(self.bounds)-360)/2,44,360,36);
        rounded(banner,NSColor.windowBackgroundColor,6);
        [message drawAtPoint:NSMakePoint(banner.origin.x+12,banner.origin.y+9)
            withAttributes:@{NSFontAttributeName:[NSFont systemFontOfSize:13],NSForegroundColorAttributeName:NSColor.labelColor}];
    }
    if (!NSIsEmptyRect(_bar)) {
        rounded(_bar,NSColor.windowBackgroundColor,6);
        [NSColor.separatorColor setFill];
        for (int i=0;i<2;i++) NSRectFill(NSMakeRect(NSMinX(_bar)+235+i*81,NSMinY(_bar)+10,1,16));
        if (_tool) rounded(_options,NSColor.windowBackgroundColor,6);
    }
}

// Render only the selected image and mark stack. No screen readback,
// toolbar, handles or selection border can enter the encoded bitmap.
- (NSImage *)render:(CGFloat)scale {
    NSInteger w=MAX(1,round(NSWidth(_rect)*scale)), h=MAX(1,round(NSHeight(_rect)*scale));
    NSBitmapImageRep *rep=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL pixelsWide:w
        pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES isPlanar:NO
        colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:32];
    NSGraphicsContext *target=[NSGraphicsContext graphicsContextWithBitmapImageRep:rep];
    if (!target) return nil;
    [NSGraphicsContext saveGraphicsState];
    CGContextRef ctx=target.CGContext;
    NSGraphicsContext.currentContext=[NSGraphicsContext graphicsContextWithCGContext:ctx flipped:YES];
    CGContextTranslateCTM(ctx,0,h);
    CGContextScaleCTM(ctx,w/NSWidth(_rect),-h/NSHeight(_rect));
    CGContextTranslateCTM(ctx,-NSMinX(_rect),-NSMinY(_rect));
    [self drawContent:NO];
    [NSGraphicsContext restoreGraphicsState];
    NSImage *result=[[NSImage alloc] initWithSize:NSMakeSize(w,h)];
    [result addRepresentation:rep];
    return result;
}

- (NSButton *)button:(NSInteger)tag symbol:(NSString *)symbol label:(NSString *)label
                   x:(CGFloat)x y:(CGFloat)y selected:(BOOL)selected {
    NSImage *icon=tag==Mosaic ? maskIcon(label) : [NSImage imageWithSystemSymbolName:symbol accessibilityDescription:label];
    NSButton *b=[NSButton buttonWithTitle:icon ? @"" : label target:self action:@selector(press:)];
    b.image=icon;
    b.bordered=NO;
    b.frame=NSMakeRect(x-12,y-12,24,24);
    b.toolTip=label;
    b.accessibilityLabel=label;
    b.tag=tag;
    b.wantsLayer=YES;
    b.layer.cornerRadius=4;
    if (selected) {
        b.layer.backgroundColor=[paint(3) colorWithAlphaComponent:0.2].CGColor;
        b.contentTintColor=paint(3);
    }
    [self addSubview:b];
    return b;
}

- (void)toolbar {
    for (NSView *v in self.subviews.copy) if (v!=_input) [v removeFromSuperview];
    _bar=NSZeroRect;
    self.needsDisplay=YES;
    if (!_selected || _gesture==Adjust) return;
    NSRect r=NSIntersectionRect(_rect,self.bounds);
    CGFloat x=MAX(8,MIN(NSMaxX(r)-390,NSWidth(self.bounds)-398));
    BOOL below=NSMaxY(r)+90<=NSHeight(self.bounds);
    CGFloat y=below ? NSMaxY(r)+8 : (NSMinY(r)>=90 ? NSMinY(r)-44 : NSMaxY(r)-44);
    _bar=NSMakeRect(x,y,390,36);
    NSArray *icons=@[@"square",@"circle",@"arrow.up.right",@"pencil",@"",@"textformat",
                      @"tag",@"arrow.uturn.backward",@"square.and.arrow.down",@"xmark",@"checkmark"];
    NSArray *labels=_chinese ? @[@"矩形",@"椭圆",@"箭头",@"画笔",@"马赛克",@"文字",@"标签",@"撤销",@"另存为",@"退出",@"完成"]
        : @[@"Rectangle",@"Ellipse",@"Arrow",@"Draw",@"Mosaic",@"Text",@"Tag",@"Undo",@"Save As",@"Exit",@"Done"];
    const int centers[]={18,50,82,114,146,178,210,260,292,340,372};
    for (Tool i=Box;i<=Done;i++) {
        NSButton *b=[self button:i symbol:icons[i-1] label:labels[i-1] x:x+centers[i-1] y:y+18 selected:_tool==i];
        if (i==Undo) b.enabled=_history.count>0;
    }
    if (!_tool) return;
    y+=below ? 46:-46;
    _options=NSMakeRect(x,y,_tool==Mosaic?382:302,36);
    for (int i=0;i<3;i++) {
        NSString *label=(_chinese?@[@"小",@"中",@"大"]:@[@"Small",@"Medium",@"Large"])[i];
        NSButton *b=[self button:20+i symbol:_tool>=Text?@"textformat":@"circle.fill" label:label
                         x:x+18+i*32 y:y+18 selected:_weights[_tool]==i && (_tool!=Mosaic || _hand)];
        b.image=[b.image imageWithSymbolConfiguration:[NSImageSymbolConfiguration configurationWithPointSize:(_tool>=Text?10:5)+i*4 weight:NSFontWeightRegular]];
        b.enabled=_tool!=Mosaic || _hand;
    }
    if (_tool==Mosaic) {
        [self button:40 symbol:@"rectangle.dashed" label:_chinese?@"区域":@"Area" x:x+124 y:y+18 selected:!_hand];
        [self button:41 symbol:@"hand.draw" label:_chinese?@"自由":@"Freehand" x:x+156 y:y+18 selected:_hand];
    }
    CGFloat paletteX=x+(_tool==Mosaic ? 204 : 124);
    NSArray *names=_chinese ? @[@"红色",@"橙色",@"绿色",@"蓝色",@"灰色",@"白色"] : @[@"Red",@"Orange",@"Green",@"Blue",@"Gray",@"White"];
    for (int i=0;i<6;i++) {
        NSButton *b=[self button:30+i symbol:@"square.fill" label:names[i] x:paletteX+i*32 y:y+18 selected:_colors[_tool]==i];
        b.contentTintColor=paint(i);
    }
}

// Undo snapshots share unchanged marks. Only a mark about to be edited
// gets a private copy, including its stroke path and text.
- (void)checkpoint {
    [_history addObject:_marks.copy];
    if (_active) {
        NSUInteger i=[_marks indexOfObjectIdenticalTo:_active];
        _active=[_active duplicate];
        _marks[i]=_active;
    }
}

- (void)commitInput {
    if (!_input) return;
    _active.label=_input.string;
    [_input removeFromSuperview];
    _input=nil;
    [self.window makeFirstResponder:self];
    if (!_active.label.length) {
        [_marks removeObjectIdenticalTo:_active];
        _active=nil;
    }
    self.needsDisplay=YES;
}

- (void)beginInput {
    NSRect r=_active.textRect;
    r.size.width=MAX(NSWidth(r),MIN(250,NSMaxX(_rect)-NSMinX(r)));
    r.size.height=MAX(44,NSHeight(r));
    _input=[[NSTextView alloc] initWithFrame:NSIntersectionRect(r,_rect)];
    _input.richText=NO;
    _input.font=[NSFont systemFontOfSize:_active.width];
    _input.textColor=_active.attributes[NSForegroundColorAttributeName];
    _input.insertionPointColor=_input.textColor;
    _input.backgroundColor=[NSColor.blackColor colorWithAlphaComponent:0.5];
    _input.string=_active.label ?: @"";
    _input.verticallyResizable=YES;
    _input.textContainerInset=NSMakeSize(1,5);
    _input.accessibilityLabel=_chinese?@"标注":@"Annotation";
    [self addSubview:_input positioned:NSWindowBelow relativeTo:nil];
    [self.window makeFirstResponder:_input];
}

- (void)press:(NSButton *)sender {
    NSInteger action=sender.tag;
    [self commitInput];
    if (action==Cancel) { _finish(nil,NO); return; }
    if (action==SaveAs || action==Done) {
        NSImage *result=[self render:_scale];
        if (result) _finish(result,action==Done);
        else NSBeep();
        return;
    }
    if (action==Undo) {
        if (_history.count) {
            _marks=[_history.lastObject mutableCopy];
            [_history removeLastObject];
        }
        _active=nil;
    } else if (action<=Tag) {
        _tool=action==_tool ? None:action;
        _active=nil;
    } else if (action>=40) {
        _hand=action==41;
    } else {
        if (action>=30) _colors[_tool]=action-30;
        else _weights[_tool]=action-20;
        if (_active && (_active.color!=_colors[_tool] || _active.weight!=_weights[_tool])) {
            [self checkpoint];
            _active.color=_colors[_tool];
            _active.weight=_weights[_tool];
        }
    }
    [self toolbar];
}

- (void)cancelOperation:(id)sender { _finish(nil,NO); }

- (NSPoint)point:(NSEvent *)e {
    NSPoint p=[self convertPoint:e.locationInWindow fromView:nil];
    return NSMakePoint(clamp(round(p.x),NSWidth(self.bounds)),clamp(round(p.y),NSHeight(self.bounds)));
}

- (NSInteger)activeHandle:(NSPoint)p {
    switch (_active.tool) {
        case Box: case Oval: return boxHandle(span(_active.a,_active.b),p,NO);
        case Arrow: return nearPoint(_active.a,p)?0:nearPoint(_active.b,p)?1:-1;
        default: return -1;
    }
}

- (FlyMark *)hit:(NSPoint)p {
    for (FlyMark *m in _marks.reverseObjectEnumerator) if ([m contains:p]) return m;
    return nil;
}

- (void)mouseMoved:(NSEvent *)event {
    _cursor=[self point:event];
    if (!_selected) {
        [self hover];
        self.needsDisplay=YES;
        [NSCursor.crosshairCursor set];
    } else if (NSPointInRect(_cursor,_bar) || (_tool && NSPointInRect(_cursor,_options))) {
        [NSCursor.arrowCursor set];
    } else if ([self activeHandle:_cursor]>=0 || (self.adjustable && boxHandle(_rect,_cursor,NO)>=0)) {
        [NSCursor.crosshairCursor set];
    } else if ([self hit:_cursor] || (self.adjustable && NSPointInRect(_cursor,_rect))) {
        [NSCursor.openHandCursor set];
    } else [NSCursor.arrowCursor set];
}

// Masks stay below ordinary annotations. Newer opaque colors cover older masks.
- (void)addMask:(FlyMark *)mask {
    NSUInteger index=0;
    while (index<_marks.count && _marks[index].tool==Mosaic) index++;
    [_marks insertObject:mask atIndex:index];
}

- (void)mouseDown:(NSEvent *)event {
    _windowFailed=NO;
    _start=_cursor=[self point:event];
    if (!_selected) {
        [self hover];
        _original=_rect;
        _gesture=SelectArea;
        return;
    }
    BOOL typing=_input!=nil;
    [self commitInput];
    if (NSPointInRect(_start,_bar) || (_tool && NSPointInRect(_start,_options))) return;
    [self.window makeFirstResponder:self];
    if (self.adjustable) {
        _handle=boxHandle(_rect,_start,NO);
        if (_handle<0 && !NSPointInRect(_start,_rect)) return;
        _original=_rect;
        _gesture=Adjust;
        [self toolbar];
        return;
    }
    if (!NSPointInRect(_start,_rect)) return;
    _handle=[self activeHandle:_start];
    if (_handle<0) _active=[self hit:_start];
    if (_active) {
        _tool=_active.tool;
        _colors[_tool]=_active.color;
        _weights[_tool]=_active.weight;
        if (_tool==Tag && nearPoint(_start,_active.a)) {
            [self checkpoint];
            _active.left=!_active.left;
        } else if (event.clickCount==2 && _tool>=Text) {
            [self checkpoint];
            [self beginInput];
        } else {
            _gesture=Edit;
            _before=_active;
        }
    } else if (!typing && _tool) {
        if (_tool==Mosaic && !_hand) {
            _gesture=SelectMask;
            self.needsDisplay=YES;
            return;
        }
        [self checkpoint];
        _active=[FlyMark new];
        _active.tool=_tool;
        _active.color=_colors[_tool];
        _active.weight=_weights[_tool];
        _active.a=_active.b=_start;
        _active.freehand=_tool==Pen || (_tool==Mosaic && _hand);
        if (_active.freehand) {
            _active.line=[NSBezierPath bezierPath];
            [_active.line moveToPoint:_start];
        }
        if (_tool==Mosaic) [self addMask:_active];
        else [_marks addObject:_active];
        if (_tool>=Text) [self beginInput];
        else _gesture=Create;
    }
    [self toolbar];
}

- (void)mouseDragged:(NSEvent *)event {
    _cursor=[self point:event];
    CGFloat dx=_cursor.x-_start.x, dy=_cursor.y-_start.y;
    switch (_gesture) {
        case SelectArea: _rect=span(_start,_cursor); break;
        case SelectMask: break; // Only the preview follows the cursor.
        case Adjust:
            if (_handle>=0) _rect=resizeBox(_original,_handle,_cursor);
            else {
                _rect.origin.x=clamp(NSMinX(_original)+dx,NSWidth(self.bounds)-NSWidth(_rect));
                _rect.origin.y=clamp(NSMinY(_original)+dy,NSHeight(self.bounds)-NSHeight(_rect));
            }
            break;
        case Create:
            _active.b=_cursor;
            [_active.line lineToPoint:_cursor];
            break;
        case Edit:
            if (_before==_active) {
                if (!dx && !dy) return;
                [self checkpoint];
                [_marks removeObjectIdenticalTo:_active];
                [_marks addObject:_active];
            }
            if (_handle<0) {
                _active.a=NSMakePoint(_before.a.x+dx,_before.a.y+dy);
                _active.b=NSMakePoint(_before.b.x+dx,_before.b.y+dy);
                if (_before.line) {
                    NSAffineTransform *t=[NSAffineTransform transform];
                    [t translateXBy:dx yBy:dy];
                    _active.line=[_before.line copy];
                    [_active.line transformUsingAffineTransform:t];
                }
            } else if (_tool==Arrow) {
                if (_handle==0) _active.a=_cursor;
                else _active.b=_cursor;
            } else {
                NSRect r=resizeBox(span(_before.a,_before.b),_handle,_cursor);
                _active.a=r.origin;
                _active.b=NSMakePoint(NSMaxX(r),NSMaxY(r));
            }
            break;
        case Idle: return;
    }
    self.needsDisplay=YES;
}

- (void)mouseUp:(NSEvent *)event {
    if (_gesture==Idle) return;
    [self mouseDragged:event];
    if (_gesture==SelectArea) {
        if (NSIsEmptyRect(_rect)) {
            _fixed=YES;
            _rect=_original;
            if (_hover) {
                _windowImage=_fetch(_hover);
                if (!_windowImage) {
                    // A crop of the desktop could expose the occluding window.
                    _windowFailed=YES;
                    _fixed=NO;
                    _gesture=Idle;
                    self.needsDisplay=YES;
                    return;
                }
            }
            if (!_windowImage) _rect=NSIntersectionRect(_rect,self.bounds);
        }
        _selected=YES;
    } else if (_gesture==SelectMask) {
        NSRect area=NSIntersectionRect(span(_start,_cursor),_rect);
        if (!NSIsEmptyRect(area)) {
            [self checkpoint];
            FlyMark *mask=[FlyMark new];
            mask.tool=Mosaic;
            mask.color=_colors[Mosaic];
            mask.a=area.origin;
            mask.b=NSMakePoint(NSMaxX(area),NSMaxY(area));
            [self addMask:mask];
        }
    } else if (_gesture==Adjust) {
        if (NSIsEmptyRect(_rect)) _rect=_original;
    } else if (_gesture==Create) {
        if (NSEqualPoints(_active.a,_active.b) && (!_active.freehand || _active.line.elementCount<=2)) {
            _marks=[_history.lastObject mutableCopy];
            [_history removeLastObject];
        }
        _active=nil;
    }
    _before=nil;
    _gesture=Idle;
    [self toolbar];
}
@end

NSView *FlyEditor(NSImage *screen, NSArray<NSDictionary *> *windows,
                  NSImage *(^fetch)(CGWindowID),
                  void (^finish)(NSImage *image, BOOL configured), BOOL chinese) {
    return [[FlyCaptureView alloc] initWithScreen:screen windows:windows fetch:fetch finish:finish chinese:chinese];
}
