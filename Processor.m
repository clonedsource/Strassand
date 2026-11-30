appended_str = ".\MatlabScripts";
run(appended_str + '\rectangle_avginner_visual.m'); % Calls the visualizer for avginner.
run(appended_str + '\rectangle_48inner_visual.m'); % Calls the visualizer for 48inner.
run(appended_str + '\rectangle_64inner_visual.m'); % Calls the visualizer for 64inner.
run(appended_str + '\rectangle_96inner_visual.m'); % Calls the visualizer for 96inner.
run(appended_str + '\rectangle_128inner_visual.m'); % Calls the visualizer for 128inner.
% Line graph of overall efficiency of square matrices (NxN) : (30,530).
run(appended_str + '\square_visual.m');
% Line graph of normwise relative error (NxN) : (30,230).
run(appended_str + '\normwise_error_visual.m');