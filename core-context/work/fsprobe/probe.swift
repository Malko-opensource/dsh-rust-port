import Foundation
import CoreServices
let base = CommandLine.arguments[1]
let fm = FileManager.default
let home = base + "/home"
try? fm.removeItem(atPath: home)
let root = home + "/.agents/skills"
try! fm.createDirectory(atPath: root, withIntermediateDirectories: true)
let start = Date()
func t() -> String { String(format: "%6.3f", Date().timeIntervalSince(start)) }
let cb: FSEventStreamCallback = { _, _, n, paths, flags, _ in
  let ps = paths.assumingMemoryBound(to: UnsafePointer<CChar>.self)
  for i in 0..<n { print("EVENT", t(), String(cString: ps[i]), String(flags[i], radix: 16)) }
}
let stream = FSEventStreamCreate(nil, cb, nil, [root] as CFArray, FSEventStreamEventId(kFSEventStreamEventIdSinceNow), 0.0,
  FSEventStreamCreateFlags(kFSEventStreamCreateFlagFileEvents | kFSEventStreamCreateFlagNoDefer))!
FSEventStreamSetDispatchQueue(stream, DispatchQueue.main)
FSEventStreamStart(stream)
func step(_ name: String, after: Double, _ f: @escaping () -> Void) {
  DispatchQueue.main.asyncAfter(deadline: .now() + after) { print("--", t(), name); f() }
}
step("add skill dir", after: 0.3) { try! fm.createDirectory(atPath: root + "/a", withIntermediateDirectories: true); try! "x".write(toFile: root + "/a/SKILL.md", atomically: false, encoding: .utf8) }
step("flat file", after: 0.6) { try! "x".write(toFile: root + "/flat.md", atomically: false, encoding: .utf8) }
step("rm skill dir", after: 0.9) { try! fm.removeItem(atPath: root + "/a") }
step("rm .agents", after: 1.2) {
  if CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "unlink" {
    unlink(root + "/flat.md"); rmdir(root); rmdir(home + "/.agents")
  } else if CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "flat" {
    unlink(root + "/flat.md")
  } else if CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "rmmk" {
    try! fm.removeItem(atPath: root)
    try! fm.createDirectory(atPath: root + "/c", withIntermediateDirectories: true)
    try! "x".write(toFile: root + "/c/SKILL.md", atomically: false, encoding: .utf8)
    print("-- replaced", t())
  } else if CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "replace" {
    try! fm.createDirectory(atPath: home + "/staging/c", withIntermediateDirectories: true)
    try! "x".write(toFile: home + "/staging/c/SKILL.md", atomically: false, encoding: .utf8)
    print("-- staged", t())
    try! fm.moveItem(atPath: root, toPath: home + "/old"); try! fm.moveItem(atPath: home + "/staging", toPath: root)
    print("-- swapped", t())
  } else { try! fm.removeItem(atPath: home + "/.agents") }
}
step("recreate", after: 1.5) { try! fm.createDirectory(atPath: root + "/b", withIntermediateDirectories: true) }
step("done", after: 2.0) { exit(0) }
dispatchMain()
