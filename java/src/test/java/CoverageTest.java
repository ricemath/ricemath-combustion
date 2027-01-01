import com.ricemath.combustion.Combustion;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has neither a Java method nor a named reason in java/README.md. */
public final class CoverageTest {
    private CoverageTest() { }

    private static String camel(String snake) {
        StringBuilder sb = new StringBuilder();
        boolean up = false;
        for (char ch : snake.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                sb.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return sb.toString();
    }

    /**
     * Runs the check. Run it from the repository root.
     *
     * @param args unused
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_combustion.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Set<String> methods = new HashSet<>();
        for (Method m : Combustion.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers())) {
                methods.add(m.getName());
            }
        }
        Matcher m = Pattern.compile("(?:int32_t|const char \\*) (rm_combustion_\\w+)\\(").matcher(header);
        int seen = 0;
        List<String> missing = new ArrayList<>();
        while (m.find()) {
            seen++;
            String c = m.group(1).substring("rm_combustion_".length());
            // The number forms of this language come with their own task.
            String base = c.replaceFirst("_(ratio|i64)$", "");
            if (!base.equals(c) && methods.contains(camel(base))) {
                continue;
            }
            boolean single = c.endsWith("_f32");
            String name = camel(single ? c.substring(0, c.length() - 4) : c);
            boolean has = methods.contains(name) || (single && methods.contains(name + "F32"));
            boolean reasoned = readme.contains("`" + m.group(1) + "`")
                    && readme.contains("Functions without a Java method");
            if (!has && !reasoned) {
                missing.add(m.group(1));
            }
        }
        if (seen < 80) {
            throw new AssertionError("header parse found only " + seen + " functions");
        }
        if (!missing.isEmpty()) {
            throw new AssertionError("no Java method and no reason in java/README.md for " + missing);
        }
        System.out.println("CoverageTest ok: " + seen + " functions");
    }
}
