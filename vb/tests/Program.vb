Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Combustion

' Plain test program for the Visual Basic calls of the C# assembly. It returns 1 when a check fails.
Module VbTests
    Private ReadOnly Failures As New List(Of String)
    Private ReadOnly Inv As CultureInfo = CultureInfo.InvariantCulture

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Failures.Add(what)
            Console.WriteLine("FAIL " & what)
        End If
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_combustion.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir
    End Function

    Private Function Numbers(s As String) As Double()
        Return s.Split(","c).Select(Function(v) Double.Parse(v, Inv)).ToArray()
    End Function

    Private Function Inputs(s As String) As Dictionary(Of String, String)
        Dim d As New Dictionary(Of String, String)
        For Each kv As String In s.Split(";"c)
            Dim p As String() = kv.Split("="c, 2)
            d(p(0)) = p(1)
        Next
        Return d
    End Function

    ' Given the rows of cases.tsv for one function, when Visual Basic calls it, then each result is inside the tolerance of the C# test.
    Private Sub Replay(root As String)
        Dim counts As New SortedDictionary(Of String, Integer)
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "fixtures", "cases.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim f As String() = line.Split(vbTab(0))
            If f(2) <> "-" OrElse f(5) <> "-" Then Continue For
            Dim i As Dictionary(Of String, String) = Inputs(f(3))
            Dim got As Double
            Select Case f(0)
                Case "area_ratio_from_mach"
                    got = Combustion.AreaRatioFromMach(Double.Parse(i("gamma"), Inv), Double.Parse(i("mach"), Inv))
                Case "stoichiometric_ratio"
                    got = Combustion.StoichiometricRatio(Numbers(i("valence")), Numbers(i("fuel")), Numbers(i("oxidizer")))
                Case Else
                    Continue For
            End Select
            Dim want As Double = Double.Parse(f(6), Inv)
            Dim unit As Double = If(f(8) = "eps", 2.220446049250313E-16, 1.0)
            Dim limit As Double = Double.Parse(f(10), Inv) * unit * Double.Parse(f(9), Inv)
            Dim n As Integer = 0
            counts.TryGetValue(f(0), n)
            counts(f(0)) = n + 1
            Check(Math.Abs(got - want) <= limit, "replay " & f(0) & " " & f(3) & ": got " & got.ToString(Inv) & " want " & want.ToString(Inv))
        Next
        Console.WriteLine("replayed " & String.Join(", ", counts.Select(Function(kv) kv.Key & "=" & kv.Value.ToString(Inv))))
        Check(counts.Count = 2, "replay: functions replayed " & counts.Count.ToString(Inv))
    End Sub

    ' Given a Single input, when Visual Basic calls the Single form, then it agrees with the Double form to 1e-5.
    Private Sub SinglePrecision()
        Dim d As Double = Combustion.AreaRatioFromMach(1.3, 2.5)
        Dim f As Single = Combustion.AreaRatioFromMach(1.3F, 2.5F)
        Check(Math.Abs(d - f) <= 0.00001 * Math.Abs(d), "single: " & f.ToString(Inv) & " vs " & d.ToString(Inv))
    End Sub

    ' Given a call that gives a structure, when Visual Basic reads its fields, then p2/p1 at Mach 2 and gamma 1.4 is 4.5.
    Private Sub RecordResult()
        Dim s As Shock = Combustion.NormalShock(1.4, 2.0)
        Check(Math.Abs(s.PRatio - 4.5) < 0.000000000001, "record: pressure ratio " & s.PRatio.ToString(Inv))
        Check(s.Mach < 1.0, "record: Mach behind the shock")
    End Sub

    ' Given the rows of uncertain_reference.tsv for arrhenius_rate, when Measured inputs without a deviation are used, then value and gradient agree.
    Private Sub MeasuredReplay(root As String)
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            Dim f As String() = line.Split(vbTab(0))
            If f(0) <> "arrhenius_rate" Then Continue For
            Dim x As Double() = Numbers(f(3))
            Dim u As Uncertain = Combustion.ArrheniusRate(Measured.Exact(x(0)), Measured.Exact(x(1)), Measured.Exact(x(2)), Measured.Exact(x(3)))
            Dim want As Double = Double.Parse(f(5), Inv)
            Check(Math.Abs(u.Value - want) <= 0.000000001 * Math.Abs(want), "measured: value " & u.Value.ToString(Inv) & " want " & want.ToString(Inv))
            Check(u.StdDev = 0.0, "measured: exact inputs give std_dev 0")
            Dim wantGrad As Double() = Numbers(f(6))
            Dim scale As Double = wantGrad.Max(Function(g) Math.Abs(g))
            Dim got As Double() = u.Gradient
            For k As Integer = 0 To wantGrad.Length - 1
                Check(Math.Abs(got(k) - wantGrad(k)) <= 0.000000001 * Math.Max(Math.Abs(wantGrad(k)), 0.001 * scale), "measured: gradient " & k.ToString(Inv))
            Next
            rows += 1
        Next
        Check(rows >= 2, "measured: rows " & rows.ToString(Inv))
        Dim w As Uncertain = Combustion.ArrheniusRate(Measured.Exact(1.0E+10), Measured.Exact(0.5), Measured.Exact(8000.0), New Measured(1000.0, 10.0))
        Check(w.StdDev > 0.0, "measured: a deviation in gives a deviation out")
    End Sub

    ' Given a rejected input, when Visual Basic calls the function, then it catches an exception with the kind and the field.
    Private Sub Errors()
        Dim caught As CombustionException = Nothing
        Try
            Combustion.AreaRatioFromMach(1.4, -1.0)
        Catch e As CombustionException
            caught = e
        End Try
        Check(caught IsNot Nothing, "errors: no exception")
        If caught IsNot Nothing Then
            Check(caught.Kind = CombustionErrorKind.InvalidInput OrElse caught.Kind = CombustionErrorKind.OutOfRange, "errors: kind " & caught.Kind.ToString())
            Check(caught.Field = "mach", "errors: field " & caught.Field)
            Check(caught.ArgumentPosition = 2, "errors: position " & caught.ArgumentPosition.ToString(Inv))
        End If
        Check(Combustion.AreaRatioFromMach(1.4, 2.0) > 1.0, "errors: process continues")
    End Sub

    ' Given the page, when each function name of its table is looked up, then the assembly has a public method of that name.
    Private Sub PageNames(root As String)
        Dim text As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As HashSet(Of String) = Combustion_Methods()
        Dim seen As Integer = 0
        For Each m As Match In Regex.Matches(text, "^\| `([A-Z]\w+)` \|", RegexOptions.Multiline)
            seen += 1
            Check(names.Contains(m.Groups(1).Value), "page: no method " & m.Groups(1).Value)
        Next
        Check(seen > 50, "page: names in the table " & seen.ToString(Inv))
    End Sub

    Private Function Combustion_Methods() As HashSet(Of String)
        Dim r As New HashSet(Of String)
        For Each mi As MethodInfo In GetType(Combustion).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            r.Add(mi.Name)
        Next
        Return r
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
        Catch e As Exception
            Failures.Add(name & ": " & e.ToString())
            Console.WriteLine("FAIL " & name & ": " & e.ToString())
        End Try
        Console.WriteLine("done " & name)
    End Sub

    Function Main() As Integer
        Dim root As String = FindRoot()
        Run("replay", Sub() Replay(root))
        Run("single", AddressOf SinglePrecision)
        Run("record", AddressOf RecordResult)
        Run("measured", Sub() MeasuredReplay(root))
        Run("errors", AddressOf Errors)
        Run("page-names", Sub() PageNames(root))
        If Failures.Count > 0 Then
            Console.WriteLine(Failures.Count.ToString(Inv) & " test(s) failed")
            Return 1
        End If
        Console.WriteLine("all Visual Basic tests passed")
        Return 0
    End Function
End Module
