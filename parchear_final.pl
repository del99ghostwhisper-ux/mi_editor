#!/usr/bin/perl
use strict;
use warnings;

my $file = 'src/lib.rs';
system("cp $file ${file}.bak3") == 0 or die "No se pudo hacer backup";

open my $fh, '<', $file or die "No se puede abrir $file: $!";
my $content = do { local $/; <$fh> };
close $fh;

# 1. Corregir campos del stub ClipProperty::Transform
$content =~ s/Transform \{ x: f32, y: f32, scale: f32, rotation: f32 \}/Transform { scale: f32, rotation_deg: f32, translate_x: f32, translate_y: f32 }/g;

# 2. Quitar el #[cfg(not(target_os = "android"))] de sync_to_engine
$content =~ s/    #\[cfg\(not\(target_os = "android"\)\)\]\n(    fn sync_to_engine\(&mut self\) \{)/$1/;

# 3. Añadir versión Android de sync_to_engine justo después del bloque original
# Buscamos el cierre del sync_to_engine original y añadimos la versión Android
$content =~ s/(            \}\);\n        \}\n\n)(    fn selected_clip_id)/$1    #[cfg(target_os = "android")]
    fn sync_to_engine(\&mut self) {
        // Stub: en Android no hay motor avio aún
    }

$2/s;

open $fh, '>', $file or die "No se puede escribir $file: $!";
print $fh $content;
close $fh;

print "✅ Parche final aplicado\n";
print "📋 Backup en ${file}.bak3\n";
