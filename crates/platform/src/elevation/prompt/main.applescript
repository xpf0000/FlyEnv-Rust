use framework "Foundation"
use scripting additions

on decoded(encoded)
    set bytes to current application's NSData's alloc()'s initWithBase64EncodedString:encoded options:0
    return (current application's NSString's alloc()'s initWithData:bytes encoding:(current application's NSUTF8StringEncoding)) as text
end decoded

-- The native parent captures this channel separately from runtime diagnostics.
-- Cancellation is a clean exit without a result, as in the original applet.
on replyToFlyEnv(statusCode, detail)
    set output to current application's NSFileHandle's fileHandleWithStandardOutput()
    set messageText to current application's NSString's stringWithString:((statusCode as text) & linefeed & detail)
    output's writeData:(messageText's dataUsingEncoding:(current application's NSUTF8StringEncoding))
end replyToFlyEnv

on run
    try
        set args to current application's NSProcessInfo's processInfo()'s arguments() as list
        if (count args) is not 3 then error "Invalid FlyEnv authorization arguments"
        set helperPath to item 2 of args
        set dataRoot to item 3 of args
        if dataRoot does not start with "/" then error "Invalid FlyEnv data path"
        set verification to "@PROFILE@"
        if verification is "production" then
            set bundlePath to current application's NSBundle's mainBundle()'s bundlePath()
            set hostContents to bundlePath's stringByDeletingLastPathComponent()'s stringByDeletingLastPathComponent()
            set expected to (hostContents's stringByAppendingPathComponent:"Resources/helper/flyenv-helper") as text
            if helperPath is not expected then error "FLYENV_HELPER_INSTALL_ERROR:helper_signature_invalid:Unexpected helper path"
            set helperPath to expected
        else
            if helperPath does not start with "/private/tmp/" then error "FLYENV_HELPER_INSTALL_ERROR:helper_signature_invalid:Unexpected development helper path"
        end if
        set ownerPair to (do shell script "/usr/bin/id -u") & ":" & (do shell script "/usr/bin/id -g")
        set cmd to "/usr/bin/env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin /bin/sh -c "
        set cmd to cmd & quoted form of my decoded("@BOOTSTRAP@") & " flyenv "
        repeat with valueRef in {helperPath, ownerPair, dataRoot, my decoded("@INSTALLER@"), my decoded("@JOB@"), verification}
            set cmd to cmd & quoted form of (contents of valueRef) & " "
        end repeat
        do shell script cmd with administrator privileges
        my replyToFlyEnv(0, "")
    on error reason number statusCode
        if statusCode is not -128 then my replyToFlyEnv(statusCode, reason)
    end try
end run
