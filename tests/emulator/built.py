"""Says whether an image was built from the sources of this tree as they are now. The build folder knows what went into it."""
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys

DEFAULTS = "sdkconfig.defaults"


def home(image):
    """The folder of the project's build. The loader's image is in a build inside that one."""
    found = [folder for folder in image.parents if (folder / "project_description.json").exists()]
    return next((f for f in found if (f / "flasher_args.json").exists()), None)


def own(folder, pattern):
    """The files of this build, and not those of another one that has its folder inside this one."""
    for at, folders, files in os.walk(folder):
        folders[:] = [f for f in folders if not (pathlib.Path(at) / f / "CMakeCache.txt").exists()]
        yield from (pathlib.Path(at) / f for f in files if pattern.fullmatch(f))


def named(text, root):
    """The files of the tree that a file of the build names, without those that the build made. It names them in full, and
    names folders too."""
    text = text.replace("\\ ", "\0")  # a space in a name, as make writes it; CMake writes a plain one in quotes
    tree = re.escape(str(root)).replace("\\ ", "[ \0]")
    for word in set(re.findall(tree + r"/[^\s\\\":;]+", text)):
        path = pathlib.Path(os.path.normpath(word.replace("\0", " ")))
        if not {"build", ".git"} & set(path.relative_to(root).parts) and path.suffix and not path.is_dir():
            yield path


def taken(recipe):
    """The files of each folder that a CMake file takes whole. The build does not see a new one there by itself."""
    for file in sorted(recipe):
        for pattern in re.findall(r"GLOB \w+ \$\{CMAKE_CURRENT_LIST_DIR\}/([^\s)]+)", file.read_text() if file.exists() else ""):
            whole = pathlib.Path(os.path.normpath(file.parent / pattern))
            yield from sorted(whole.parent.glob(whole.name))


def why_not(image, root, idf):
    """Why the image is not to be used, or None. A source of the same time as the image counts as newer."""
    if not image.exists():
        return "it is not built"
    root, image = root.resolve(), image.resolve()
    if not (build := home(image)):
        return "its folder is no finished build"
    about = json.loads((build / "project_description.json").read_text())
    project = pathlib.Path(about["project_path"]).resolve()
    if root not in project.parents:
        return "its folder was set up for another tree"
    if about["git_revision"] != idf:
        return f"it was built with ESP-IDF {about['git_revision']}, and not {idf}"
    # The partition table is made by the project's build. The part that makes it is named like the folder it is put in.
    whole = (image.parent / "CMakeCache.txt").exists()
    inner, part = (image.parent, image.parent) if whole else (build, build / "esp-idf" / image.parent.name)
    sources = set()
    for file in own(part, re.compile(r".*\.d|build\.make")):
        sources |= set(named(file.read_text(errors="replace"), root))
    if not sources:
        return "its folder does not say what it was built from"
    # The build reads the CMake files anew without making the image anew, if they change nothing in it.
    made = inner / "CMakeFiles"
    recipe = set(named((made / "Makefile.cmake").read_text(), root))
    if whole and (new := next((f for f in taken(recipe) if f not in sources), None)):
        return f"{new.relative_to(root)} is new, and not in it"
    # They are read into sdkconfig once, when the folder is made. A part of the project may have some of its own.
    settings = {file for folder in {project, *(f.parent for f in recipe)} if (file := folder / DEFAULTS).exists()}
    for files, result in ((sources - recipe if whole else sources, image), (recipe, made / "cmake.check_cache"), (settings, build / "sdkconfig")):
        for file in sorted(files):
            if not file.exists():
                return f"{file.relative_to(root)} is gone since"
            if file.stat().st_mtime_ns >= result.stat().st_mtime_ns:
                return f"{file.relative_to(root)} is newer"
    return None


def wanted_idf(root):
    """The version that CI builds with."""
    return re.search(r"espressif/idf:(v[\d.]+)", (root / ".github/workflows/ci.yml").read_text())[1]


def line(images, root):
    """What a run ran on, in one line for a proof: the commit, what is not committed, and the sums of the images."""
    git = lambda *a: subprocess.run(["git", "-C", root, *a], capture_output=True, text=True).stdout
    commit = git("rev-parse", "--short=10", "HEAD").strip() or "no commit"
    open_files = [entry[3:] for entry in git("status", "--porcelain").splitlines()]
    sums = ", ".join(f"{name} {hashlib.sha256(file.read_bytes()).hexdigest()[:8]}" for name, file in images.items())
    return f"on {commit}{' with changes in ' + ', '.join(open_files) if open_files else ''}: {sums}"


if __name__ == "__main__":
    # python3 tests/emulator/built.py <image>...: says why one is not to be used, and fails then.
    top = pathlib.Path(__file__).resolve().parents[2]
    wrong = [f"{image}: {why}" for image in sys.argv[1:] if (why := why_not(pathlib.Path(image), top, wanted_idf(top)))]
    sys.exit("\n".join(wrong) or None)
