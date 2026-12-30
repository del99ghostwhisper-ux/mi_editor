#!/usr/bin/perl
use strict;
use warnings;

my $file = 'Cargo.toml';
system("cp $file ${file}.bak") == 0 or die "No se pudo hacer backup";

open my $fh, '<', $file or die "No se puede abrir $file: $!";
my $content = do { local $/; <$fh> };
close $fh;

# Reemplazar todo el bloque [package.metadata.android] hacia abajo
$content =~ s/\[package\.metadata\.android\].*/[package.metadata.android]
use_aapt2 = true
package = "com.ghostwhisper.mieditor"
build_targets = ["aarch64-linux-android"]
apk_name = "mi_editor"

[package.metadata.android.sdk]
min_sdk_version = 26
target_sdk_version = 35

[package.metadata.android.application]
label = "Mi Editor"

[[package.metadata.android.application.activity]]
name = "android.app.NativeActivity"
exported = true
config_changes = "orientation|keyboardHidden|screenSize"

[[package.metadata.android.application.activity.meta_data]]
name = "android.app.lib_name"
value = "mi_editor"

[[package.metadata.android.application.activity.intent_filter]]
actions = ["android.intent.action.MAIN"]
categories = ["android.intent.category.LAUNCHER"]

[[package.metadata.android.uses_permission]]
name = "android.permission.READ_EXTERNAL_STORAGE"
max_sdk_version = 32

[[package.metadata.android.uses_permission]]
name = "android.permission.READ_MEDIA_VIDEO"
/s;

open $fh, '>', $file or die "No se puede escribir $file: $!";
print $fh $content;
close $fh;

print "✅ Cargo.toml parcheado\n";
