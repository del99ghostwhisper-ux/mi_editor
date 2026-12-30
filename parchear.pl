#!/usr/bin/perl
use strict;
use warnings;

my $file = 'src/lib.rs';

# Backup
system("cp $file ${file}.bak") == 0 or die "No se pudo hacer backup";

open my $fh, '<', $file or die "No se puede abrir $file: $!";
my $content = do { local $/; <$fh> };
close $fh;

# 1. Gatear el use avio
$content =~ s/^use avio::\{Clip, Command, Editor, EncoderConfig, Timeline\};/#[cfg(not(target_os = "android"))]\nuse avio::{Clip, Command, Editor, EncoderConfig, Timeline};/m;

# 2. Reemplazar avio::ClipProperty por ClipProperty (alias condicional)
$content =~ s/avio::ClipProperty/ClipProperty/g;

# 3. Añadir stubs de ClipProperty para Android + alias para escritorio
my $stubs = q{
// --- Stubs Android / alias escritorio para ClipProperty ---
#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub enum ClipProperty {
    Opacity(f32),
    Volume(f32),
    Transform { x: f32, y: f32, scale: f32, rotation: f32 },
}

#[cfg(not(target_os = "android"))]
use avio::ClipProperty;
// ---------------------------------------------------------
};

# Insertar después del use avio gateado
$content =~ s/(#\[cfg\(not\(target_os = "android"\)\)\]\nuse avio::\{[^}]+\};\n)/$1$stubs\n/;

open $fh, '>', $file or die "No se puede escribir $file: $!";
print $fh $content;
close $fh;

print "✅ Parche aplicado a $file\n";
print "📋 Backup en ${file}.bak\n";
print "⚠️  Revisa las líneas donde aparecía avio::ClipProperty\n";
