package Combustion_Example is
   type Line_Writer is access procedure (Line : String);
   --  Runs the example of docs/ada.md and sends each output line to Put.
   procedure Run (Put : not null Line_Writer);
end Combustion_Example;
