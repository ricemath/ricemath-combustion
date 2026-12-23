package com.ricemath.combustion;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** Finds the C library and makes the calls into it. */
@SuppressWarnings("restricted")
final class Library {
    static final String PROPERTY = "ricemath.combustion.lib";
    static final String VARIABLE = "RICEMATH_COMBUSTION_LIB";
    private static final String NAME = "ricemath_combustion_capi";
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Library() { }

    private static final class Holder {
        static final SymbolLookup LOOKUP = open();
    }

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        if (os.startsWith("windows")) {
            os = "windows";
        } else if (os.startsWith("mac") || os.equals("darwin")) {
            os = "macos";
        } else if (os.startsWith("linux")) {
            os = "linux";
        }
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    private static SymbolLookup open() {
        String file = System.mapLibraryName(NAME);
        String platform = platform();
        String resource = "/native/" + platform + "/" + file;
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(VARIABLE);
        }
        try {
            if (path != null && !path.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            }
            try (InputStream in = Library.class.getResourceAsStream(resource)) {
                if (in != null) {
                    Path directory = Files.createTempDirectory("ricemath-combustion-");
                    Path tmp = directory.resolve(file);
                    // Delete in reverse registration order: the file before its private directory.
                    directory.toFile().deleteOnExit();
                    tmp.toFile().deleteOnExit();
                    Files.copy(in, tmp);
                    Arena arena = Arena.ofShared();
                    try {
                        SymbolLookup lookup = SymbolLookup.libraryLookup(tmp, arena);
                        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                            // Unload before deletion, including on Windows where a loaded DLL is locked.
                            arena.close();
                            try {
                                Files.deleteIfExists(tmp);
                                Files.deleteIfExists(directory);
                            } catch (IOException ignored) {
                                // The registered exit deletions retry after all shutdown hooks.
                            }
                        }, "ricemath-combustion-cleanup"));
                        return lookup;
                    } catch (RuntimeException | Error e) {
                        arena.close();
                        throw e;
                    }
                }
            }
            throw new IOException("jar does not hold " + resource);
        } catch (IllegalArgumentException | IOException | UnsupportedOperationException e) {
            throw new CombustionException(ErrorKind.LIBRARY_NOT_FOUND, "cannot load the C library for "
                    + platform + " from " + resource + ". Set the system property " + PROPERTY
                    + " or the environment variable " + VARIABLE + " to the path of " + file
                    + " (" + e.getMessage() + ")");
        }
    }

    private static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, n -> {
            MemorySegment address = Holder.LOOKUP.find(n).orElseThrow(() -> new CombustionException(
                    ErrorKind.LIBRARY_NOT_FOUND, "the C library has no function " + n));
            return Linker.nativeLinker().downcallHandle(address, descriptor);
        });
    }

    static int call(String name, FunctionDescriptor descriptor, Object... args) {
        try {
            return (int) handle(name, descriptor).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static MemorySegment callPointer(String name, FunctionDescriptor descriptor, Object... args) {
        try {
            return (MemorySegment) handle(name, descriptor).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }
}
