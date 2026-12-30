#!/usr/bin/perl
use strict;
use warnings;

my $file = 'src/lib.rs';
system("cp $file ${file}.bak2") == 0 or die "No se pudo hacer backup";

open my $fh, '<', $file or die "No se puede abrir $file: $!";
my $content = do { local $/; <$fh> };
close $fh;

# 1. Reemplazar los stubs de ClipProperty por stubs completos (Editor, Timeline, Command)
$content =~ s|// --- Stubs Android / alias escritorio para ClipProperty ---.*?// ---------------------------------------------------------|// --- Stubs Android ---
#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub enum ClipProperty {
    Opacity(f32),
    Volume(f32),
    Transform { x: f32, y: f32, scale: f32, rotation: f32 },
}

#[cfg(target_os = "android")]
#[derive(Debug)]
pub struct Editor;

#[cfg(target_os = "android")]
impl Editor {
    pub fn new(_timeline: Timeline) -> Self { Editor }
    pub fn apply(&self, _cmd: &Command) -> Result<(), String> { Ok(()) }
}

#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub enum Command {
    SetClipProperty { clip: String, property: ClipProperty },
}

#[cfg(target_os = "android")]
#[derive(Debug, Clone)]
pub struct Timeline;

#[cfg(not(target_os = "android"))]
use avio::{Clip, Command, Editor, EncoderConfig, Timeline, ClipProperty};
// ---------------------------------------------------------|s;

# 2. Gatear sync_to_engine para Android (no-op)
$content =~ s|(    fn sync_to_engine\(&mut self\) \{)|    #[cfg(not(target_os = "android"))]\n$1|;

# Insertar versión Android de sync_to_engine después del bloque original
$content =~ s|(        let _ = self\.editor\.apply\(&Command::SetClipProperty \{\s*clip: clip_id\.clone\(\),\s*property: ClipProperty::Transform \{[^}]+\},\s*\}\);\s*\})|$1

    #[cfg(target_os = "android")]
    fn sync_to_engine(&mut self) {
        // Stub: en Android no hay motor avio aún
    }|s;

# 3. Gatear la creación del Editor en new()
$content =~ s|(        Self \{\s*editor: Editor::new\(timeline\),)|        Self \{
            #[cfg(not(target_os = "android"))]
            editor: Editor::new(timeline),
            #[cfg(target_os = "android")]
            editor: Editor,|s;

# 4. Gatear el parámetro timeline en new()
$content =~ s|(    fn new\(timeline: Timeline\) -> Self \{)|    fn new(#[cfg(not(target_os = "android"))] timeline: Timeline) -> Self {|;

open $fh, '>', $file or die "No se puede escribir $file: $!";
print $fh $content;
close $fh;

print "✅ Parche avio completo aplicado\n";
print "📋 Backup en ${file}.bak2\n";
