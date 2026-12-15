import { installDemoRuntime } from './mock';

const params = new URLSearchParams(location.search);
if (params.get('recording') === '1') document.title = 'Clipora demo recording';
installDemoRuntime(params);
if (params.get('view') === 'shelf' && params.get('backdrop') === '1') {
  document.body.style.background = 'linear-gradient(135deg, #191327, #34234b 55%, #18182c)';
  document.body.style.minHeight = '100vh';
}
void import('../main');
