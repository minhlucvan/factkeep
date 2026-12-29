// Which of these programs stand behind a wall of this agent. The words are 1 on a Mac with a chip of Apple or else 0, a file that
// no agent may read, and the marks of its walls. The numbers of the programs come over the input. It only asks.
function run([isApple, beside, ...marks]) {
  ObjC.import("Foundation")
  // The path is one of a changing number of words. Those lie on the stack of an Apple chip, so its five free places are filled.
  const filled = isApple === "1" ? [0, 0, 0, 0, 0] : []
  ObjC.bindFunction("sandbox_check", ["int", ["int", "char *", "int", ...filled.map(() => "long"), "char *"]])
  const PATH = 1, QUIET = 0x40000000
  const may = (id, path) => $.sandbox_check(id, "file-read-data", PATH | QUIET, ...filled, path) === 0
  const input = $.NSFileHandle.fileHandleWithStandardInput.readDataToEndOfFile
  const ids = $.NSString.alloc.initWithDataEncoding(input, $.NSUTF8StringEncoding).js.split(/\s+/).filter(Boolean).map(Number)
  return "behind " + ids.filter((id) => marks.some((mark) => may(id, mark)) && !may(id, beside)).join(" ")
}
