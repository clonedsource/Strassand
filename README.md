This is the master repository for my Analysis of Strassen Matrix Multiplication Project for APPM 3310.
There is a StrassandBuild.zip file, which has a Processor.m file you run for visualizing all the data, and a Strassand.exe file you run to generate the data Processor.m uses for visualization!
So if you want to just simulate the data (the .zip version is about 10x faster due to .exe's being more optimized!) then do the following:
  1. Download StrassandBuild.zip
  2. Unzip it.
  3. Run Strassand.exe (TO COMPLETION!)
  4. Run Processor.m (IN MATLAB MOST LIKELY!)

If you want to do fun stuff with the rust files, here is your discretion:

!! IM NOT RESPONSIBLE IF YOU BREAK THE CODE !!

!! TO MAKE THE CODE WORK PROPERLY WITH CARGO RUN, COMMENT OUT LINE 12, UNCOMMENT OUT LINE 13 !!

For building the project (rust files)
  1. Comment out line 13, uncomment out line 12
  2. Run 'cargo build --release' in the a terminal which has its current directory as Strassand (one layer above src)
  3. Move the Strassand.exe file from the target release folder to the Strassand directory (yet again, its one layer above src)

Hope you enjoyed a collaboration between ETHAN and VINCENT!
Have a happy holidays!
