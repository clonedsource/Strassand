% Read as strings -> Doesn't break parsing.
T = readtable('../LocalData/Exports/method_diff_sensitivity.csv', 'VariableNamingRule', 'preserve', 'TextType', 'string');

% Extracts dimensions out of (X,Y) -> X Y.
parseDim = @(col) cell2mat(cellfun(@(s) str2double(s), ...
    regexp(col, '\d+', 'match'), 'UniformOutput', false));
A = parseDim(T{:,1});   % [rowsA, colsA]

% Axes: N count.
x = A(:,1);

% Height: Normwise Relative Error of Naive (column 3, already numeric) [INTO PERCENTAGE]
z = 100 * T{:,3};
% Height (2nd): Normwise Relative Error of Strassen (column 3, already numeric) [INTO PERCENTAGE]
z2 = 100 * T{:,4};
% Height (3rd): Ratio of Normwise Relative Error (Strassen / Naive) (column 6, already numeric)
z3 = T{:,6};


% Line of Error
figure;
theme(gcf, 'light')
title('Normwise Relative Error (Naive) - (30, 230)');
% subtitle('Strassen more efficient when >1.0 | Strassen less efficient when <1.0');
xlabel('Dim size'); ylabel('Normwise Relative Error (%)');
line(x,z, 'Color', 'r');
xlim([30, 230]);
ylim([0,.0001]);
% Line of Compute Time Ratio
figure;
theme(gcf, 'light')
title('Normwise Relative Error (Strassen) - (30, 230)');
% subtitle('Strassen faster when >1.0 | Strassen slower when <1.0');
xlabel('Dim size'); ylabel('Normwise Relative Error (%)');
line(x,z2, 'Color', 'b');
xlim([30, 230]);
ylim([0,.0001]);
% Overlay.
figure;
theme(gcf, 'light')
title('(OVERLAY) Normwise Relative Error (Naive & Strassen) - (30, 230)');
% subtitle('Strassen faster when >1.0 | Strassen slower when <1.0');
xlabel('Dim size'); ylabel('Normwise Relative Error (%)');
line(x,z2, 'Color', 'b');
line(x,z, 'Color', 'r');
legend('Strassen', 'Naive');
xlim([30, 230]);
ylim([0,.0001]);
% Ratio of Normwise Relative Errors (Strassen / Naive)
figure;
theme(gcf, 'light')
title('Ratio of Normwise Relative Error (Strassen / Naive) - (30, 230)');
% subtitle('Strassen faster when >1.0 | Strassen slower when <1.0');
xlabel('Dim size'); ylabel('Ratio of Normwise Relative Error');
line(x,z3, 'Color', 'g');
xlim([30, 230]);
