#import <AppKit/AppKit.h>

// Screen and editor coordinates are logical points on the primary display.
// The returned bitmap retains the physical resolution of the capture.
NSView *FlyEditor(NSImage *screen, NSArray<NSDictionary *> *windows,
                  NSImage *(^fetch)(CGWindowID),
                  void (^finish)(NSImage *image, BOOL configured), BOOL chinese);
