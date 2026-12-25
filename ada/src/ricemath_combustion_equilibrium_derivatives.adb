with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Equilibrium_TP;

package body Ricemath_Combustion_Equilibrium_Derivatives is
   use Ricemath_Combustion;
   use Data;
   package F is new Ricemath_Combustion_Floats (Real);
   package L is new Ricemath_Combustion_Linalg (Real, Data);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   function Ok return Status
   is (Success, 0, 0, "", "");
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Equilibrium_Derivatives_Work_Len
     (Elements, Species : Natural) return Natural
   is (2 * (Elements + 1) * (Elements + 1) + 2 * (Elements + 1) + 2 * Species);

   --  Atoms of element K in species J; the closing row (K = elements) is 1.
   function Coeff (S : Data.System; K, J : Natural) return Real;
   function Coeff (S : Data.System; K, J : Natural) return Real is
   begin
      if K = S.B'Length then
         return 1.0;
      end if;
      return S.Formula (S.Formula'First + K * S.Species'Length + J);
   end Coeff;

   function Equilibrium_Derivatives
     (System     : Data.System;
      T, P_Ratio : Real;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Result     : out Derivatives) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
      M        : constant Natural := Elements + 1;
      Eq       : Equilibrium;
      Matrix   : Real_Array (0 .. M * M - 1) := [others => 0.0];
      Copy     : Real_Array (0 .. M * M - 1);
      Rhs_T    : Real_Array (0 .. M - 1) := [others => 0.0];
      Rhs_P    : Real_Array (0 .. M - 1) := [others => 0.0];
      Total    : Real := 0.0;
      Cp_Froz  : Real := 0.0;
      Reaction : Real := 0.0;
      V        : Real;
      Error    : Status := Ok;
   begin
      Result :=
        (Equilibrium => (0.0, 0.0, 0),
         Cp_R        => 0.0,
         Cv_R        => 0.0,
         Dlnv_Dlnt   => 0.0,
         Dlnv_Dlnp   => 0.0,
         Gamma       => 0.0,
         Gamma_S     => 0.0);
      if Work'Length < Equilibrium_Derivatives_Work_Len (Elements, Count) then
         return
           Invalid ("work", "shorter than equilibrium_derivatives_work_len");
      end if;
      Error := E.Equilibrium_TP (System, T, P_Ratio, Options, N, Work, Eq);
      if Error.Kind /= Success then
         return Error;
      end if;
      for X of N loop
         Total := Total + X;
      end loop;
      for J in 0 .. Count - 1 loop
         Error :=
           Cp_R (System.Species (System.Species'First + J).all, Eq.T, V);
         if Error.Kind /= Success then
            return Error;
         end if;
         Cp_Froz := Cp_Froz + N (N'First + J) * V;
      end loop;
      for K in 0 .. M - 1 loop
         declare
            Sum_A  : Real := 0.0;
            Sum_AH : Real := 0.0;
         begin
            for I in 0 .. M - 1 loop
               declare
                  Sum : Real := 0.0;
               begin
                  for J in 0 .. Count - 1 loop
                     Sum :=
                       Sum
                       + Coeff (System, K, J)
                         * Coeff (System, I, J)
                         * N (N'First + J);
                  end loop;
                  Matrix (K * M + I) :=
                    (if I = Elements and then K = Elements
                     then Sum - Total
                     else Sum);
               end;
            end loop;
            for J in 0 .. Count - 1 loop
               declare
                  A : constant Real := Coeff (System, K, J) * N (N'First + J);
               begin
                  Sum_A := Sum_A + A;
                  Error :=
                    H_RT
                      (System.Species (System.Species'First + J).all, Eq.T, V);
                  if Error.Kind /= Success then
                     return Error;
                  end if;
                  Sum_AH := Sum_AH + A * V;
               end;
            end loop;
            Rhs_T (K) := -Sum_AH;
            Rhs_P (K) := Sum_A;
         end;
      end loop;
      Copy := Matrix;
      Error := L.Solve_Dense (M, Matrix, Rhs_T);
      if Error.Kind /= Success then
         return Error;
      end if;
      Error := L.Solve_Dense (M, Copy, Rhs_P);
      if Error.Kind /= Success then
         return Error;
      end if;
      declare
         Dlnn_T : constant Real := Rhs_T (M - 1);
         Dlnn_P : constant Real := Rhs_P (M - 1);
      begin
         for J in 0 .. Count - 1 loop
            declare
               Sum : Real := 0.0;
               H   : Real;
            begin
               for I in 0 .. Elements - 1 loop
                  Sum := Sum + Coeff (System, I, J) * Rhs_T (I);
               end loop;
               Error :=
                 H_RT (System.Species (System.Species'First + J).all, Eq.T, H);
               if Error.Kind /= Success then
                  return Error;
               end if;
               Reaction := Reaction + N (N'First + J) * H * (Dlnn_T + Sum + H);
            end;
         end loop;
         declare
            Heat      : constant Real := Cp_Froz + Reaction;
            Expansion : constant Real := 1.0 + Dlnn_T;
            Pressure  : constant Real := Dlnn_P - 1.0;
            Isochoric : constant Real :=
              Heat + Total * Expansion * Expansion / Pressure;
            Gamma     : constant Real := Heat / Isochoric;
         begin
            Result :=
              (Equilibrium => Eq,
               Cp_R        => Heat,
               Cv_R        => Isochoric,
               Dlnv_Dlnt   => Expansion,
               Dlnv_Dlnp   => Pressure,
               Gamma       => Gamma,
               Gamma_S     => -Gamma / Pressure);
         end;
      end;
      return Ok;
   end Equilibrium_Derivatives;

   function Equilibrium_Sound_Speed
     (System     : Data.System;
      T, P_Ratio : Real;
      Molar_Mass : Data.Real_Array;
      Options    : Data.Options;
      N, Work    : in out Data.Real_Array;
      Speed      : out Real) return Status
   is
      D     : Derivatives;
      Error : Status := Ok;
      Mass  : Real := 0.0;
   begin
      Speed := 0.0;
      if Molar_Mass'Length /= System.Species'Length then
         return Invalid ("molar_mass", "must have one value for each species");
      end if;
      for X of Molar_Mass loop
         if not F.Is_Finite (X) or else X <= 0.0 then
            return Invalid ("molar_mass", "must be finite and greater than 0");
         end if;
      end loop;
      Error :=
        Equilibrium_Derivatives (System, T, P_Ratio, Options, N, Work, D);
      if Error.Kind /= Success then
         return Error;
      end if;
      for J in 0 .. N'Length - 1 loop
         Mass := Mass + N (N'First + J) * Molar_Mass (Molar_Mass'First + J);
      end loop;
      Speed :=
        F.Sqrt
          (D.Gamma_S
           * D.Equilibrium.N_Total
           * Gas_Constant
           * D.Equilibrium.T
           / Mass);
      return Ok;
   end Equilibrium_Sound_Speed;
end Ricemath_Combustion_Equilibrium_Derivatives;
