#import "Output.h"
extern char *FlyWritePNG(const char *json, const unsigned char *bytes,
                         size_t size);

static void errorMessage(BOOL zh, NSString *message) {
  NSAlert *a = [NSAlert new];
  a.messageText = zh ? @"保存截图失败" : @"Could not save screenshot";
  a.informativeText = message;
  [a runModal];
}

static void publish(NSDictionary *options, NSData *png, BOOL zh) {
  dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
    NSData *data = [NSJSONSerialization dataWithJSONObject:options
                                                   options:0
                                                     error:nil];
    NSString *input = [[NSString alloc] initWithData:data
                                            encoding:NSUTF8StringEncoding];
    char *result = FlyWritePNG(input.UTF8String, png.bytes, png.length);
    NSString *response = [NSString stringWithUTF8String:result];
    extern void FlyFreePNG(char *);
    FlyFreePNG(result);
    NSDictionary *output = [NSJSONSerialization
        JSONObjectWithData:[response dataUsingEncoding:NSUTF8StringEncoding]
                   options:0
                     error:nil];
    dispatch_async(dispatch_get_main_queue(), ^{
      if (output[@"error"]) {
        errorMessage(zh, output[@"error"]);
        return;
      }
      if (output[@"path"]) {
        [NSWorkspace.sharedWorkspace activateFileViewerSelectingURLs:@[
          [NSURL fileURLWithPath:output[@"path"]]
        ]];
        return;
      }
      NSSavePanel *panel = [NSSavePanel savePanel];
      panel.allowedFileTypes = @[ @"png" ];
      panel.canCreateDirectories = YES;
      panel.showsHiddenFiles = YES;
      panel.nameFieldStringValue = output[@"name"];
      if (output[@"dir"])
        panel.directoryURL = [NSURL fileURLWithPath:output[@"dir"]];
      if ([panel runModal] == NSModalResponseOK)
        publish(@{@"selected" : panel.URL.path}, png, zh);
    });
  });
}

void FlyOutput(NSImage *image, BOOL configured, NSDictionary *request) {
  BOOL zh = [request[@"zh"] boolValue];
  NSBitmapImageRep *rep = [[NSBitmapImageRep alloc]
      initWithCGImage:[image CGImageForProposedRect:NULL
                                            context:nil
                                              hints:nil]];
  NSData *png = [rep representationUsingType:NSBitmapImageFileTypePNG
                                  properties:@{}];
  if (!png.length) {
    errorMessage(zh, zh ? @"无法生成 PNG" : @"Could not encode PNG");
    return;
  }
  NSPasteboard *pasteboard = NSPasteboard.generalPasteboard;
  [pasteboard clearContents];
  if (![pasteboard setData:png forType:NSPasteboardTypePNG])
    errorMessage(zh, zh ? @"复制失败，将继续保存"
                        : @"Copy failed. Saving will continue.");
  NSDate *date = [NSDate date];
  NSISO8601DateFormatter *formatter = [NSISO8601DateFormatter new];
  formatter.formatOptions = NSISO8601DateFormatWithInternetDateTime |
                            NSISO8601DateFormatWithFractionalSeconds;
  publish(
      @{
        @"dir" : configured ? request[@"dir"] : @"",
        @"name" : request[@"name"],
        @"timestamp" : @((long long)date.timeIntervalSince1970),
        @"datetime" : [formatter stringFromDate:date],
        @"uuid" : NSUUID.UUID.UUIDString.lowercaseString
      },
      png, zh);
}
