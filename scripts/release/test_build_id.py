"""packaging/build_id.py: the binary does not depend on the update of gcc's
package of the build machine (the reproducible job of 0.9.3)."""
import importlib.util
import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SCRIPT = os.path.join(ROOT, "packaging", "build_id.py")
spec = importlib.util.spec_from_file_location("build_id", SCRIPT)
build_id = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build_id)

TOOLS = all(shutil.which(t) for t in ("cc", "objcopy"))


@unittest.skipUnless(TOOLS, "needs cc and objcopy")
class BuildId(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()

    def tearDown(self):
        shutil.rmtree(self.d)

    def build(self, name, body, comment):
        # The same source name and folder (both go into the symbols).
        work = os.path.join(self.d, "src")
        os.makedirs(work, exist_ok=True)
        src = os.path.join(work, "x.c")
        out = os.path.join(self.d, name)
        with open(src, "w") as f:
            f.write("int main(void) { return %s; }\n" % body)
        subprocess.run(["cc", "-O1", "-s", "-Wl,--build-id=sha1", "-o", out, "x.c"], cwd=work, check=True)
        # Another update of the toolchain: another text in .comment.
        note = os.path.join(self.d, name + ".comment")
        with open(note, "wb") as f:
            f.write(comment)
        subprocess.run(["objcopy", "--remove-section=.comment", "--add-section", ".comment=" + note, out], check=True)
        return out

    def normalize(self, path):
        subprocess.run(["objcopy", "--remove-section=.comment", path], check=True)
        subprocess.run(["python3", SCRIPT, path], check=True)
        with open(path, "rb") as f:
            return f.read()

    def test_two_toolchain_updates_give_the_same_binary(self):
        a = self.build("a", "0", b"GCC: (Ubuntu 11.4.0-1ubuntu1~22.04.3) 11.4.0\0")
        b = self.build("b", "0", b"GCC: (Ubuntu 11.4.0-1ubuntu1~22.04.4) 11.4.0\0rustc\0")
        with open(a, "rb") as fa, open(b, "rb") as fb:
            self.assertNotEqual(fa.read(), fb.read())
        self.assertEqual(self.normalize(a), self.normalize(b))

    def test_other_code_gets_another_build_id(self):
        a = self.normalize(self.build("a", "0", b"x\0"))
        c = self.normalize(self.build("c", "41 + 1", b"x\0"))
        ia, ic = (build_id.build_id_desc(x) for x in (a, c))
        self.assertNotEqual(a[ia[0]:ia[0] + ia[1]], c[ic[0]:ic[0] + ic[1]])
        self.assertNotEqual(a[ia[0]:ia[0] + ia[1]], bytes(ia[1]))

    def test_a_file_with_its_comment_is_refused(self):
        a = self.build("a", "0", b"GCC: x\0")
        r = subprocess.run(["python3", SCRIPT, a], capture_output=True)
        self.assertNotEqual(r.returncode, 0)

    def test_twice_is_the_same_as_once(self):
        a = self.build("a", "0", b"x\0")
        once = self.normalize(a)
        subprocess.run(["python3", SCRIPT, a], check=True)
        with open(a, "rb") as f:
            self.assertEqual(f.read(), once)


if __name__ == "__main__":
    unittest.main()
