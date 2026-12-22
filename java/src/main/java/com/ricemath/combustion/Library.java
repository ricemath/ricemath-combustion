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

    private static SymbolLookup open() {
        String file = System.mapLibraryName(NAME);
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(VARIABLE);
        }
        try {
            if (path != null && !path.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            }
            try (InputStream in = Library.class.getResourceAsStream("/com/ricemath/combustion/native/" + file)) {
                if (in != null) {
                    Path tmp = Files.createTempFile("ricemath-", "-" + file);
                    tmp.toFile().deleteOnExit();
                    Files.copy(in, tmp, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
                    return SymbolLookup.libraryLookup(tmp, Arena.global());
                }
            }
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException | IOException | UnsupportedOperationException e) {
            throw new CombustionException(ErrorKind.LIBRARY_NOT_FOUND, "cannot load the C library file " + file
                    + ". Set the system property " + PROPERTY + " or the environment variable " + VARIABLE
                    + " to the path of " + file + " (" + e.getMessage() + ")");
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
