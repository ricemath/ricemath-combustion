with Ricemath_Combustion_Floats;

package body Ricemath_Combustion_Roots is
   package F is new Ricemath_Combustion_Floats (Real);
   function Sign (V : Real) return Integer
   is (if V > 0.0 then 1 elsif V < 0.0 then -1 else 0);
   function Root
     (Evaluate :
        not null access function (T : Real; V : out Real) return Status;
      A, B     : Real;
      Value    : out Real) return Status
   is
      Left          : Real := A;
      Right         : Real := B;
      Fa, Fb, C, Fc : Real;
      Last          : Integer := 0;
   begin
      Value := 0.0;
      declare
         S : constant Status := Evaluate (Left, Fa);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      declare
         S : constant Status := Evaluate (Right, Fb);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      if Sign (Fa) = 0 then
         Value := Left;
      elsif Sign (Fb) = 0 then
         Value := Right;
      elsif Sign (Fa) = Sign (Fb)
        or else not F.Is_Finite (Fa)
        or else not F.Is_Finite (Fb)
      then
         return Missing ("the target is outside the range of the search");
      else
         for I in 1 .. 200 loop
            C := (Left * Fb - Right * Fa) / (Fb - Fa);
            if not (C > Real'Min (Left, Right) and C < Real'Max (Left, Right))
            then
               C := Left + (Right - Left) * 0.5;
            end if;
            declare
               S : constant Status := Evaluate (C, Fc);
            begin
               if S.Kind /= Success then
                  return S;
               end if;
            end;
            if Sign (Fc) = 0 then
               Value := C;
               return (Success, 0, 0, "", "");
            elsif Sign (Fc) = Sign (Fb) then
               Right := C;
               Fb := Fc;
               if Last = 2 then
                  Fa := Fa * 0.5;
               end if;
               Last := 2;
            else
               Left := C;
               Fa := Fc;
               if Last = 1 then
                  Fb := Fb * 0.5;
               end if;
               Last := 1;
            end if;
            if abs (Right - Left)
              <= 4.0 * F.Epsilon * Real'Max (abs Left, abs Right)
            then
               Value := (if abs Fa < abs Fb then Left else Right);
               return (Success, 0, 0, "", "");
            end if;
         end loop;
         return (No_Convergence, 0, 0, "", "", 200);
      end if;
      return (Success, 0, 0, "", "");
   end Root;
   function Temperature_Root
     (Evaluate :
        not null access function (T : Real; V : out Real) return Status;
      Lo, Hi   : Real;
      Value    : out Real) return Status
   is
      Good                     : Real := (Lo + Hi) * 0.5;
      Fg, Ft, Edge, Bad, Trial : Real;
      Relative_C64             : constant Long_Float := 1.0E-3;
      Relative                 : constant Real := Real (Relative_C64);
      Refining                 : Boolean := False;
      Halvings                 : Natural := 0;
   begin
      Value := 0.0;
      declare
         S : constant Status := Evaluate (Good, Fg);
      begin
         if S.Kind /= Success then
            return S;
         end if;
      end;
      Edge := (if Fg > 0.0 then Lo else Hi);
      Bad := Edge;
      loop
         if Fg = 0.0 then
            Value := Good;
            return (Success, 0, 0, "", "");
         end if;
         if (Refining
             and then (Halvings = 30
                       or else abs (Bad - Good) < Relative * abs Good))
           or else Good = Edge
         then
            return
              Missing ("the target is outside the solvable temperature range");
         end if;
         Trial := Good + ((if Refining then Bad else Edge) - Good) * 0.5;
         if not Refining and then abs (Edge - Good) <= Relative * abs Good then
            Trial := Edge;
         end if;
         declare
            S : constant Status := Evaluate (Trial, Ft);
         begin
            if Refining then
               Halvings := Halvings + 1;
            end if;
            if S.Kind = Success then
               if Ft = 0.0 or else (Ft > 0.0) /= (Fg > 0.0) then
                  return Root (Evaluate, Trial, Good, Value);
               end if;
               Good := Trial;
               Fg := Ft;
            elsif Numerical (S) then
               Bad := Trial;
               Refining := True;
            else
               return S;
            end if;
         end;
      end loop;
   end Temperature_Root;
end Ricemath_Combustion_Roots;
