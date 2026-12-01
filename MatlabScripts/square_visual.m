% Read as strings -> Doesn't break parsing.
T = readtable('../LocalData/Exports/method_diff_square_aggregate.csv', 'VariableNamingRule', 'preserve', 'TextType', 'string');

% Extracts dimensions out of (X,Y) -> X Y.
parseDim = @(col) cell2mat(cellfun(@(s) str2double(s), ...
    regexp(col, '\d+', 'match'), 'UniformOutput', false));
A = parseDim(T{:,1});   % [rowsA, colsA]

% Axes: N count.
x = A(:,1);

% Height: Multi Count Ratio (column 8, already numeric)
z = T{:,8};
% Height (2nd): Compute Time Ratio (column 7, already numeric)
z2 = T{:,7};

% Line of Efficiency
figure;
theme(gcf, 'light')
title('Compute Ratio (Naive / Strassen) - (30, 530)');
subtitle('Strassen more efficient when >1.0 | Strassen less efficient when <1.0');
xlabel('Dim size'); ylabel('Compute Ratio (Naive / Strassen)');
line(x,z, 'Color', 'r');
xlim([30, 530]);
% Line of Compute Time Ratio
figure;
theme(gcf, 'light')
title('Compute Time Ratio (Naive / Strassen) - (30, 530)');
subtitle('Strassen faster when >1.0 | Strassen slower when <1.0');
xlabel('Dim size'); ylabel('Compute Time Ratio (Naive / Strassen)');
line(x,z2, 'Color', 'b');
xlim([30, 530]);
% Overlay.
figure;
theme(gcf, 'light')
title('(OVERLAY) Compute Time Ratio & Compute Ratio (Naive / Strassen) - (30, 530)');
subtitle('Strassen faster/more efficient when >1.0 | Strassen slower/less efficient when <1.0');
xlabel('Dim size'); ylabel('Compute Time Ratio & Compute Ratio (Naive / Strassen)');
line(x,z2, 'Color', 'b');
line(x,z, 'Color', 'r');
line([30,530],[1,1]);
legend('Compute Time Ratio', 'Compute Ratio');
xlim([30, 530]);