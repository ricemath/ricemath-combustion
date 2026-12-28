Imports System.Globalization
Imports RiceMath.Combustion

Module Example
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        Dim area As Double = Combustion.AreaRatioFromMach(1.4, 2.0)
        Console.WriteLine("area ratio at Mach 2: " & area.ToString("F4", inv))

        Dim shock As Shock = Combustion.NormalShock(1.4, 2.0)
        Console.WriteLine("Mach behind the shock: " & shock.Mach.ToString("F4", inv))

        Dim k As Uncertain = Combustion.ArrheniusRate(Measured.Exact(1.0E+10), Measured.Exact(0.5), Measured.Exact(8000.0), New Measured(1000.0, 10.0))
        Console.WriteLine("k = " & k.Value.ToString("0.000000e+0", inv) & " +/- " & k.StdDev.ToString("0.000e+0", inv))

        Try
            Combustion.AreaRatioFromMach(1.4, -1.0)
        Catch e As CombustionException
            Console.WriteLine(e.Kind.ToString() & ": argument " & e.ArgumentPosition.ToString(inv) & " (" & e.Field & "): " & e.Reason)
        End Try
    End Sub
End Module
