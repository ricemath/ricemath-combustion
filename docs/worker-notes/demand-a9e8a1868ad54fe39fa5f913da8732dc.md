I inspected the worked examples page and found that the failing test embeds it with include_str!.
The reported failure occurs in the unpacked package, so I am checking whether Cargo omits the page from the package archive.
I will keep the examples unchanged unless their execution check reveals a mismatch.
Next I will make a focused package metadata or test change and run the relevant checks.
