import {
  Box,
  Checkbox,
  Code,
  Divider,
  Heading,
  Image,
  Link,
  ListItem,
  OrderedList,
  Table,
  Tbody,
  Td,
  Text,
  Th,
  Thead,
  Tr,
  UnorderedList,
  chakra,
  useColorMode,
} from '@chakra-ui/react';
import { ReactNode, isValidElement } from 'react';
import { Components } from 'react-markdown';
import { Prism as SyntaxHighlighter } from 'react-syntax-highlighter';
import {
  coldarkCold,
  nord,
} from 'react-syntax-highlighter/dist/esm/styles/prism';

const useCodeBackground = () => {
  const { colorMode } = useColorMode();
  return colorMode === 'light' ? '#DEE3EB' : '#1A1A1A';
};

const CodeBlock = ({
  className,
  children,
}: {
  className?: string;
  children?: ReactNode;
}) => {
  const { colorMode } = useColorMode();

  const background = useCodeBackground();

  const match = /language-(\w+)/.exec(className || '');

  return match ? (
    <SyntaxHighlighter
      PreTag='div'
      customStyle={{
        borderRadius: '10px',
        fontSize: '14px',
        background,
      }}
      language={match[1]}
      style={colorMode === 'light' ? coldarkCold : nord}
    >
      {String(children).replace(/\n$/, '')}
    </SyntaxHighlighter>
  ) : (
    <Code
      background={background}
      borderRadius='xl'
      className={className}
      display='block'
      fontFamily='"Fira Code", Consolas, Monaco, "Andale Mono", "Ubuntu Mono", monospace'
      fontSize='sm'
      overflow='auto'
      p='4'
      w='full'
      whiteSpace='pre'
    >
      {children}
    </Code>
  );
};

const InlineCode = ({ children }: { children?: ReactNode }) => {
  const background = useCodeBackground();

  return (
    <Code background={background} borderRadius='md' p='1'>
      {children}
    </Code>
  );
};

const headingSizes = ['2xl', 'xl', 'lg', 'md', 'sm', 'xs'];

const heading =
  (level: number): Components['h1'] =>
  ({ children }) => (
    <Heading as={`h${level}` as 'h1'} size={headingSizes[level - 1]}>
      {children}
    </Heading>
  );

export const components: Components = {
  p: ({ children }) => <Text fontWeight='medium'>{children}</Text>,

  em: ({ children }) => (
    <Text fontWeight='medium' as='em'>
      {children}
    </Text>
  ),

  blockquote: ({ children }) => (
    <Box borderLeft='4px' borderColor='gray.300' pl={2} lineHeight='lg'>
      <Text color={'gray'} fontStyle='italic' fontWeight='medium'>
        {children}
      </Text>
    </Box>
  ),

  pre: ({ children }) => (
    <chakra.pre>
      {isValidElement<{ className?: string; children?: ReactNode }>(
        children
      ) ? (
        <CodeBlock className={children.props.className}>
          {children.props.children}
        </CodeBlock>
      ) : (
        children
      )}
    </chakra.pre>
  ),

  code: ({ children }) => <InlineCode>{children}</InlineCode>,

  del: ({ children }) => <Text as='del'>{children}</Text>,

  hr: () => <Divider />,

  a: ({ href, children }) => <Link href={href}>{children}</Link>,

  img: ({ src, alt }) => <Image src={src} alt={alt} />,

  ul: ({ children }) => (
    <UnorderedList
      fontWeight='medium'
      pl={4}
      styleType='disc'
      sx={{ ul: { listStyleType: 'circle' } }}
    >
      {children}
    </UnorderedList>
  ),

  ol: ({ children }) => (
    <OrderedList fontWeight='medium' pl={4} styleType='decimal'>
      {children}
    </OrderedList>
  ),

  li: ({ className, children }) => (
    <ListItem
      fontWeight='medium'
      listStyleType={className?.includes('task-list-item') ? 'none' : 'inherit'}
    >
      {children}
    </ListItem>
  ),

  input: ({ type, checked }) =>
    type === 'checkbox' ? (
      <Checkbox isChecked={checked} isReadOnly mr='2' verticalAlign='middle' />
    ) : null,

  h1: heading(1),
  h2: heading(2),
  h3: heading(3),
  h4: heading(4),
  h5: heading(5),
  h6: heading(6),

  table: ({ children }) => <Table>{children}</Table>,

  thead: ({ children }) => <Thead>{children}</Thead>,

  tbody: ({ children }) => <Tbody>{children}</Tbody>,

  tr: ({ children }) => <Tr>{children}</Tr>,

  td: ({ children }) => <Td>{children}</Td>,

  th: ({ children }) => <Th>{children}</Th>,
};
