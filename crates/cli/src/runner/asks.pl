# Asks macOS for the arguments and the environment of a program, by its number, and says "read" if a word is in them. Before
# that it says "own" if it may ask that of itself: without that, nothing was tried. Our own programs cannot make this call.
my ($id, $word) = @ARGV;
sub asked {
    my ($size, $all) = (pack("Q", 1 << 20), "\0" x (1 << 20));
    return syscall(202, pack("i3", 1, 49, $_[0]), 3, $all, $size, 0, 0) == 0 ? $all : "";
}
print "own " if asked($$) ne "";
print "read" if index(asked($id), $word) >= 0;
