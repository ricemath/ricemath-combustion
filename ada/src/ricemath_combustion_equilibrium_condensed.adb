with Ricemath_Combustion_Floats;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Equilibrium_TP;

package body Ricemath_Combustion_Equilibrium_Condensed is
   use Ricemath_Combustion;
   use Data;
   use type Iteration_Count;
   package F is new Ricemath_Combustion_Floats (Real);
   package L is new Ricemath_Combustion_Linalg (Real, Data);
   package E is new
     Ricemath_Combustion_Equilibrium_TP (Real, Data, T_Range, G_RT);
   function Ok return Status
   is (Success, 0, 0, "", "");
   function Invalid (Name, Reason : String) return Status
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);
   function Equilibrium_Condensed_Work_Len
     (Elements, Species : Natural) return Natural
   is
      M : constant Natural := Elements + Species + 2;
   begin
      return M * M + M + 4 * Species;
   end Equilibrium_Condensed_Work_Len;

   function Check_Formula
     (System : Data.System; Gas : Natural) return Status;
   function Check_Formula
     (System : Data.System; Gas : Natural) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
      function Atom (I, J : Natural) return Real
      is (System.Formula (System.Formula'First + I * Count + J));
   begin
      if Gas = 0 or else Gas > Count then
         return Invalid ("gas_species", "must be in 1..=species");
      end if;
      for J in 0 .. Count - 1 loop
         if not (for some I in 0 .. Elements - 1 => Atom (I, J) > 0.0) then
            return
              Invalid ("formula", "every species must contain an element");
         end if;
      end loop;
      return Ok;
   end Check_Formula;

   function Check_Temperature
     (System : Data.System; T, P_Ratio : Real) return Status;
   function Check_Temperature
     (System : Data.System; T, P_Ratio : Real) return Status
   is
      Lo, Hi : Real;
      Ranged : constant Status := E.Search_Range (System.Species.all, Lo, Hi);
   begin
      if Ranged.Kind /= Success then
         return Ranged;
      end if;
      if not F.Is_Finite (T) or else T <= 0.0 then
         return Invalid ("t", "must be finite and greater than 0");
      elsif T < Lo or else T > Hi then
         return (Out_Of_Range, 1, 0, "t", "");
      elsif not F.Is_Finite (P_Ratio) or else P_Ratio <= 0.0 then
         return Invalid ("p_ratio", "must be finite and greater than 0");
      end if;
      return Ok;
   end Check_Temperature;

   function Check_Options
     (System  : Data.System;
      Options : Data.Options;
      N, Work : Data.Real_Array) return Status;
   function Check_Options
     (System  : Data.System;
      Options : Data.Options;
      N, Work : Data.Real_Array) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
   begin
      if not F.Is_Finite (Options.Tol)
        or else Options.Tol <= 0.0
        or else Options.Tol >= 1.0
      then
         return
           Invalid ("tol", "must be finite, greater than 0 and less than 1");
      elsif Options.Max_Iter = 0 then
         return Invalid ("max_iter", "must be at least 1");
      elsif N'Length /= Count then
         return Invalid ("n", "must have one value per species");
      elsif Work'Length < Equilibrium_Condensed_Work_Len (Elements, Count) then
         return
           Invalid ("work", "shorter than equilibrium_condensed_work_len");
      end if;
      return Ok;
   end Check_Options;

   function Equilibrium_Condensed_TP
     (System      : Data.System;
      Gas_Species : Natural;
      T, P_Ratio  : Real;
      Options     : Data.Options;
      N, Work     : in out Data.Real_Array;
      Result      : out Data.Equilibrium) return Status
   is
      Elements : constant Natural := System.B'Length;
      Count    : constant Natural := System.Species'Length;
      Gas      : constant Natural := Gas_Species;
      M        : constant Natural := Elements + 1 + Count - Gas_Species;
      function Atom (I, J : Natural) return Real
      is (System.Formula (System.Formula'First + I * Count + J));
   begin
      Result := (T, 0.0, 0);
      declare
         Check : constant Status := Check_Formula (System, Gas);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      declare
         Check : constant Status := Check_Temperature (System, T, P_Ratio);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      declare
         Check : constant Status := Check_Options (System, Options, N, Work);
      begin
         if Check.Kind /= Success then
            return Check;
         end if;
      end;
      declare
         W      : constant Natural := Work'First;
         Matrix : Real_Array renames Work (W .. W + M * M - 1);
         Rhs    : Real_Array renames Work (W + M * M .. W + M * M + M - 1);
         G0     : constant Natural := W + M * M + M;
         G      : Real_Array renames Work (G0 .. G0 + Count - 1);
         Logs   : Real_Array renames Work (G0 + Count .. G0 + 2 * Count - 1);
         Steps  : Real_Array renames
           Work (G0 + 2 * Count .. G0 + 3 * Count - 1);
         Active : Real_Array renames
           Work (G0 + 3 * Count .. G0 + 4 * Count - 1);
         Lnp    : constant Real := F.Ln (P_Ratio);
         Total  : Real := 0.0;
         Warm   : Boolean := True;
         Start  : Real := 0.0;

         function Mu (J : Natural) return Real;
         function Potential (J : Natural) return Real;
         procedure Assemble;
         function Balanced return Boolean;
         function Update_Phases return Boolean;
         function Init_Potentials return Status;
         procedure Init_Moles;
         procedure Compute_Steps (Dn : Real; Size : in out Real);
         procedure Apply_Steps
           (Lam : Real; Solid_Size : out Real; Removed : out Boolean);
         function Gas_Total return Real;

         function Mu (J : Natural) return Real
         is (G (G'First + J) + Logs (Logs'First + J) - Total + Lnp);

         function Potential (J : Natural) return Real is
            Sum : Real := 0.0;
         begin
            for I in 0 .. Elements - 1 loop
               Sum := Sum + Atom (I, J) * Rhs (Rhs'First + I);
            end loop;
            return Sum;
         end Potential;

         procedure Assemble is
            Residual, Ak, Ai : Real;
         begin
            Matrix := [others => 0.0];
            Rhs := [others => 0.0];
            for K in 0 .. M - 1 loop
               if K <= Elements then
                  Residual :=
                    (if K < Elements
                     then System.B (System.B'First + K)
                     else F.Exp (Total));
                  for J in 0 .. Count - 1 loop
                     Ak :=
                       (if K < Elements
                        then Atom (K, J)
                        elsif J < Gas
                        then 1.0
                        else 0.0);
                     Residual := Residual - Ak * N (N'First + J);
                     if J < Gas then
                        Residual := Residual + Ak * N (N'First + J) * Mu (J);
                        for I in 0 .. Elements loop
                           Ai := (if I < Elements then Atom (I, J) else 1.0);
                           Matrix (Matrix'First + K * M + I) :=
                             Matrix (Matrix'First + K * M + I)
                             + Ak * N (N'First + J) * Ai;
                        end loop;
                     elsif Active (Active'First + J) = 1.0 then
                        Matrix
                          (Matrix'First + K * M + Elements + 1 + J - Gas) :=
                          Ak;
                     end if;
                  end loop;
                  if K = Elements then
                     Matrix (Matrix'First + K * M + Elements) :=
                       Matrix (Matrix'First + K * M + Elements)
                       - F.Exp (Total);
                  end if;
                  Rhs (Rhs'First + K) := Residual;
               else
                  declare
                     J : constant Natural := Gas + K - Elements - 1;
                  begin
                     if Active (Active'First + J) = 1.0 then
                        for I in 0 .. Elements - 1 loop
                           Matrix (Matrix'First + K * M + I) := Atom (I, J);
                        end loop;
                        Rhs (Rhs'First + K) := G (G'First + J);
                     else
                        Matrix (Matrix'First + K * M + K) := 1.0;
                     end if;
                  end;
               end if;
            end loop;
         end Assemble;

         function Balanced return Boolean is
            Sum, Scale, Term : Real;
         begin
            for I in 0 .. Elements - 1 loop
               Sum := 0.0;
               Scale := 0.0;
               for J in 0 .. Count - 1 loop
                  Term := Atom (I, J) * N (N'First + J);
                  Sum := Sum + Term;
                  Scale := Scale + abs Term;
               end loop;
               if abs (Sum - System.B (System.B'First + I))
                 > Options.Tol * (Scale + abs System.B (System.B'First + I))
               then
                  return False;
               end if;
            end loop;
            return True;
         end Balanced;

         function Update_Phases return Boolean is
            Worst   : Real := -Options.Tol;
            Add     : Integer := -1;
            Reduced : Real;
         begin
            for J in Gas .. Count - 1 loop
               if Active (Active'First + J) = 0.0 then
                  Reduced := G (G'First + J) - Potential (J);
                  if Reduced < Worst then
                     Worst := Reduced;
                     Add := J;
                  end if;
               end if;
            end loop;
            if Add >= 0 then
               Active (Active'First + Add) := 1.0;
               return True;
            end if;
            return False;
         end Update_Phases;
         function Init_Potentials return Status is
         begin
            for J in 0 .. Count - 1 loop
               declare
                  Error : constant Status :=
                    G_RT
                      (System.Species (System.Species'First + J).all,
                       T,
                       G (G'First + J));
               begin
                  if Error.Kind /= Success then
                     return Error;
                  elsif not F.Is_Finite (G (G'First + J)) then
                     return
                       Invalid
                         ("thermo", "chemical potentials must be finite");
                  end if;
               end;
            end loop;
            return Ok;
         end Init_Potentials;

         procedure Init_Moles is
         begin
            for J in 0 .. Count - 1 loop
               declare
                  V : constant Real := N (N'First + J);
               begin
                  Warm :=
                    Warm
                    and then F.Is_Finite (V)
                    and then (if J < Gas then V > 0.0 else V >= 0.0);
               end;
            end loop;
            for V of System.B.all loop
               Start := Start + V;
            end loop;
            Start := Start / 2.0;
            Active := [others => 0.0];
            for J in 0 .. Count - 1 loop
               if J < Gas then
                  if not Warm then
                     N (N'First + J) := Start;
                  end if;
                  Logs (Logs'First + J) := F.Ln (N (N'First + J));
                  Total := Total + N (N'First + J);
               else
                  N (N'First + J) := 0.0;
                  Logs (Logs'First + J) := 0.0;
               end if;
            end loop;
            Total := F.Ln (Total);
         end Init_Moles;

         procedure Compute_Steps (Dn : Real; Size : in out Real) is
         begin
            for J in 0 .. Count - 1 loop
               if J < Gas then
                  Steps (Steps'First + J) := -Mu (J) + Potential (J) + Dn;
                  Size := Real'Max (Size, abs Steps (Steps'First + J));
               else
                  Steps (Steps'First + J) :=
                    Rhs (Rhs'First + Elements + 1 + J - Gas);
               end if;
            end loop;
         end Compute_Steps;

         procedure Apply_Steps
           (Lam : Real; Solid_Size : out Real; Removed : out Boolean)
         is
            Relative : Real;
         begin
            Solid_Size := 0.0;
            Removed := False;
            for J in 0 .. Count - 1 loop
               if J < Gas then
                  Logs (Logs'First + J) :=
                    Logs (Logs'First + J) + Lam * Steps (Steps'First + J);
                  N (N'First + J) := F.Exp (Logs (Logs'First + J));
               else
                  N (N'First + J) :=
                    N (N'First + J) + Lam * Steps (Steps'First + J);
                  if N (N'First + J) < 0.0 then
                     N (N'First + J) := 0.0;
                     Active (Active'First + J) := 0.0;
                     Removed := True;
                  end if;
                  Relative := abs Steps (Steps'First + J) / F.Exp (Total);
                  Solid_Size := Real'Max (Solid_Size, Relative);
               end if;
            end loop;
         end Apply_Steps;

         function Gas_Total return Real is
            Sum : Real := 0.0;
         begin
            for J in 0 .. Gas - 1 loop
               Sum := Sum + N (N'First + J);
            end loop;
            return Sum;
         end Gas_Total;
      begin
         declare
            Error : constant Status := Init_Potentials;
         begin
            if Error.Kind /= Success then
               return Error;
            end if;
         end;
         Init_Moles;
         for It in Iteration_Count range 1 .. Options.Max_Iter loop
            declare
               Dn, Size, Lam, Solid_Size : Real;
               Removed                   : Boolean;
               Finite                    : Boolean := True;
            begin
               Assemble;
               declare
                  Error : constant Status := L.Solve_Dense (M, Matrix, Rhs);
               begin
                  if Error.Kind /= Success then
                     return Error;
                  end if;
               end;
               Dn := Rhs (Rhs'First + Elements);
               Size := abs Dn;
               Compute_Steps (Dn, Size);
               exit when not F.Is_Finite (Size);
               Lam := (if Size > 2.0 then 2.0 / Size else 1.0);
               Total := Total + Lam * Dn;
               Apply_Steps (Lam, Solid_Size, Removed);
               for V of N loop
                  Finite := Finite and then F.Is_Finite (V);
               end loop;
               exit when not Finite;
               if not Removed
                 and then Size <= Options.Tol
                 and then Solid_Size <= Options.Tol
                 and then Balanced
                 and then not Update_Phases
               then
                  Result := (T, Gas_Total, It);
                  return Ok;
               end if;
            end;
         end loop;
      end;
      return (No_Convergence, 0, 0, "", "", Options.Max_Iter);
   end Equilibrium_Condensed_TP;
end Ricemath_Combustion_Equilibrium_Condensed;
